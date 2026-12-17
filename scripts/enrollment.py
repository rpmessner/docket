"""Local consent. The private grant is also the registration for the polling adapter.

Only schedule while grant() returns a token. Bind each worker to that token;
revocation invalidates even work overtaken by an immediate re-enrollment.
"""
from contextlib import contextmanager
import fcntl
import hashlib
import json
import os
from pathlib import Path
import re
import sys
import tempfile
import uuid

from mac.install import install_lock


SOURCE = 'github.com/rpmessner/docket'


def update_root():
    return Path.home() / '.local/share/docket/updater'


def identity(path):
    if path.is_symlink() or not path.is_file():
        raise ValueError(f'Unmanaged install at {path}')
    digest = hashlib.sha256()
    with path.open('rb') as file:
        for chunk in iter(lambda: file.read(1024 * 1024), b''):
            digest.update(chunk)
    return [path.stat().st_mode, digest.hexdigest()]


def review_cli():
    cli = Path.home() / '.cargo/bin/docket'
    if cli.parent.resolve() == cli.parent and not cli.is_symlink() and cli.is_file():
        return identity(cli)
    return None


def read(path):
    return json.loads(path.read_text())


def write(path, data):
    with tempfile.NamedTemporaryFile(dir=path.parent, mode='w', delete=False) as file:
        json.dump(data, file)
        file.flush()
        os.fsync(file.fileno())
    os.replace(file.name, path)


def validate(root):
    if root.resolve() != root or root.stat().st_mode & 0o077 or root.stat().st_uid != os.getuid():
        raise ValueError('unsafe generation root')


@contextmanager
def consent_lock(root):
    # Never hold this across a build. The install lock may already be held.
    if root.resolve() != root:
        raise ValueError('redirected generation root')
    root.mkdir(mode=0o700, parents=True, exist_ok=True)
    validate(root)
    fd = os.open(root, os.O_RDONLY | os.O_NOFOLLOW | os.O_DIRECTORY)
    try:
        fcntl.flock(fd, fcntl.LOCK_EX)
        yield
    finally:
        os.close(fd)


@contextmanager
def locked_install():
    # Mac manual installs lock bin. Raw Linux cargo install locks crate metadata.
    directory = Path.home() / '.cargo/bin'
    if directory.resolve() != directory:
        raise ValueError('redirected cargo root')
    with install_lock(directory):
        if sys.platform == 'darwin':
            yield
            return
        metadata = directory.parent / '.crates.toml'
        fd = os.open(metadata, os.O_RDWR | os.O_CREAT | os.O_NOFOLLOW, 0o600)
        try:
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
            yield
        finally:
            os.close(fd)


def grant(root):
    path = root / 'enrollment.json'
    try:
        validate(root)
        if (path.is_symlink() or not path.is_file() or path.stat().st_mode & 0o077
                or path.stat().st_uid != os.getuid()):
            return None
        data = read(path)
        token = data['token']
        if (type(data['version']) is int and data == dict(version=1, source=SOURCE, token=token, cli=data['cli'])
                and re.fullmatch('[0-9a-f]{32}', token)):
            return token
    except (FileNotFoundError, KeyError, TypeError, json.JSONDecodeError, UnicodeError):
        return None
    return None


def enroll(root, reviewed=None):
    with consent_lock(root):
        path = root / 'enrollment.json'
        if not grant(root):
            if path.exists() or path.is_symlink():
                raise ValueError('invalid enrollment; revoke first')
            write(path, dict(version=1, source=SOURCE, token=uuid.uuid4().hex, cli=reviewed))


def revoke(root):
    if root.exists():
        with consent_lock(root):
            (root / 'enrollment.json').unlink(missing_ok=True)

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
import schedule_os


SOURCE = 'github.com/rpmessner/docket'


def valid_desktop(desktop):
    if not isinstance(desktop, dict) or set(desktop.keys()) != {'name', 'id'}:
        return False
    name, machine_id = desktop['name'], desktop['id']
    if not isinstance(name, str) or not isinstance(machine_id, str):
        return False
    if not name or not machine_id or name.startswith('-'):
        return False
    return not any(c.isspace() or ord(c) < 32 or ord(c) == 127 for c in name + machine_id)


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


def valid_alias(alias):
    return (isinstance(alias, str)
            and bool(re.fullmatch('[A-Za-z0-9._-]{1,64}', alias))
            and not alias.startswith('-')
            and not alias.startswith('.'))


def registration(root):
    path = root / 'enrollment.json'
    try:
        validate(root)
        if (path.is_symlink() or not path.is_file() or path.stat().st_mode & 0o077
                or path.stat().st_uid != os.getuid()):
            return None
        data = read(path)
        token = data['token']
        desktop = data.get('desktop')
        alias = data.get('alias')
        expected = dict(version=1, source=SOURCE, token=token, cli=data['cli'])
        if 'desktop' in data:
            if desktop is not None and not valid_desktop(desktop):
                return None
            expected['desktop'] = desktop
        if 'alias' in data:
            if alias is not None and not valid_alias(alias):
                return None
            expected['alias'] = alias
        if (type(data['version']) is int and data == expected
                and re.fullmatch('[0-9a-f]{32}', token)):
            return dict(version=1, source=SOURCE, token=token, cli=data['cli'], desktop=desktop, alias=alias)
    except (FileNotFoundError, KeyError, TypeError, json.JSONDecodeError, UnicodeError):
        return None
    return None


def grant(root):
    record = registration(root)
    return record['token'] if record else None


def enroll(root, reviewed=None, desktop=None, alias=None):
    if desktop is not None and not valid_desktop(desktop):
        raise ValueError('invalid desktop identity')
    if alias is not None and not valid_alias(alias):
        raise ValueError('invalid machine alias')
    with consent_lock(root):
        path = root / 'enrollment.json'
        if not grant(root):
            if path.exists() or path.is_symlink():
                raise ValueError('invalid enrollment; revoke first')
            record = dict(version=1, source=SOURCE, token=uuid.uuid4().hex, cli=reviewed)
            if desktop is not None:
                record['desktop'] = desktop
            if alias is not None:
                record['alias'] = alias
            write(path, record)


def revoke(root):
    if root.exists():
        with consent_lock(root):
            (root / 'enrollment.json').unlink(missing_ok=True)
    schedule_os.withdraw()

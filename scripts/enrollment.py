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
import shutil
import subprocess
import sys
import tempfile
import uuid

from mac.install import install_lock
import schedule_os


SOURCE = 'github.com/rpmessner/docket'
SOURCE_URL = f'https://{SOURCE}.git'
SOURCE_REFS = '+refs/heads/*:refs/heads/*'
MISSING_CARGO_RECORD = ('This enrollment predates the recorded Cargo path. '
                        'Run scripts/bootstrap --revoke and enroll again.')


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


SCHEDULER_PATH = '/usr/bin:/bin:/usr/sbin:/sbin'  # launchd's default.


def toolchain_path(cargo, path):
    """Search path for a build: the recorded toolchain folder first, so cargo finds its own rustc."""
    cargo = str(cargo)
    return f'{os.path.dirname(cargo)}:{path}' if os.path.isabs(cargo) else path


def runs(cargo, tool=None):
    """Whether `tool` (default cargo) starts under the scheduler's PATH with cargo's folder first."""
    env = dict(os.environ, PATH=toolchain_path(cargo, SCHEDULER_PATH))
    try:
        return subprocess.run([str(tool or cargo), '--version'], env=env, capture_output=True,
                              timeout=60).returncode == 0
    except (OSError, subprocess.SubprocessError):
        return False


def resolve_toolchain(cargo):
    """Return the real cargo behind a version manager's shim, or refuse if it cannot build unattended.

    The shim needs the manager on PATH, which launchd lacks. Ask rustc for its sysroot (the shim
    resolves that for us) and use the toolchain's own binaries, then run both under launchd's PATH.
    """
    cargo = Path(cargo)
    rustc = shutil.which('rustc')
    if rustc is not None and not runs(cargo):
        try:
            sysroot = subprocess.run([rustc, '--print', 'sysroot'], text=True, capture_output=True,
                                     timeout=60).stdout.strip()
        except (OSError, subprocess.SubprocessError):
            sysroot = ''
        real = Path(sysroot) / 'bin' / 'cargo'
        if sysroot and real.is_file() and os.access(real, os.X_OK) and (real.parent / 'rustc').is_file():
            cargo = real
    for tool in (cargo, 'rustc'):
        if not runs(cargo, tool):
            raise ValueError(f"Cannot enroll: {Path(tool).name} does not run under the scheduler's PATH "
                             f'({SCHEDULER_PATH}). '
                             'Install a Rust toolchain that does not depend on a shell-only version manager.')
    return cargo


def require_distinct_alias(alias, desktop):
    if desktop is not None and isinstance(alias, str) and alias.casefold() == desktop['name'].casefold():
        raise ValueError('The alias names this machine, not the pinned desktop. Choose a different alias.')


def build_source(root):
    return {'path': str(root / 'source.git'), 'remote': 'origin'}


def canonical_build_source(path):
    if path.is_symlink() or not path.is_dir():
        return False
    env = {k: v for k, v in os.environ.items() if not k.startswith('GIT_')}
    try:
        for key, expected in (('remote.origin.url', SOURCE_URL), ('remote.origin.fetch', SOURCE_REFS)):
            config = subprocess.run(['git', '--git-dir', str(path), 'config', '--local', '--get-all', key],
                                    env=env, text=True, capture_output=True, timeout=5)
            if config.returncode or config.stdout.splitlines() != [expected]:
                return False
        return True
    except (OSError, subprocess.SubprocessError, UnicodeError):
        return False


def prepare_build_source(root):
    path = Path(build_source(root)['path'])
    if path.is_symlink() or path.exists():
        if not canonical_build_source(path):
            raise ValueError('Existing updater source is not a canonical Docket mirror.')
        return
    env = {k: v for k, v in os.environ.items() if not k.startswith('GIT_')}
    env['GIT_TERMINAL_PROMPT'] = '0'
    try:
        with tempfile.TemporaryDirectory(dir=root) as scratch:
            staged = Path(scratch) / 'source.git'
            subprocess.run(['git', 'clone', '--quiet', '--bare', '--no-tags',
                            '--origin', 'origin', '--', SOURCE_URL, str(staged)],
                           env=env, check=True, timeout=120)
            subprocess.run(['git', '-C', str(staged), 'config', '--local', 'remote.origin.fetch', SOURCE_REFS],
                           env=env, check=True, timeout=5)
            staged.rename(path)
    except (OSError, subprocess.SubprocessError) as error:
        raise ValueError('Could not clone the canonical Docket source; check Git and network access.') from error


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
        if 'build_source' in data:
            expected['build_source'] = build_source(root)
        for tool in ('hc', 'cargo'):
            if tool in data:
                if not isinstance(data[tool], str) or not Path(data[tool]).is_absolute():
                    return None
                expected[tool] = data[tool]
        if (type(data['version']) is int and data == expected
                and re.fullmatch('[0-9a-f]{32}', token)):
            return dict(expected, desktop=desktop, alias=alias)
    except (FileNotFoundError, KeyError, TypeError, json.JSONDecodeError, UnicodeError):
        return None
    return None


def grant(root):
    record = registration(root)
    return record['token'] if record else None


def enroll(root, reviewed=None, desktop=None, alias=None, *, hc=None, cargo=None, provision_source=False):
    if desktop is not None and not valid_desktop(desktop):
        raise ValueError('invalid desktop identity')
    if alias is not None and not valid_alias(alias):
        raise ValueError('invalid machine alias')
    require_distinct_alias(alias, desktop)
    tools = {}
    for tool, path in (('hc', hc), ('cargo', cargo)):
        if path is not None:
            if not Path(path).is_absolute():
                raise ValueError(f'absolute {tool} path required')
            tools[tool] = str(path)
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
            record.update(tools)
            if provision_source:
                prepare_build_source(root)
                record['build_source'] = build_source(root)
            write(path, record)


def revoke(root):
    if root.exists():
        with consent_lock(root):
            (root / 'enrollment.json').unlink(missing_ok=True)
    schedule_os.withdraw()

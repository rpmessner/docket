"""Local executor for `docket updater table --json`. No scheduler or network.

The enrollment adapter provisions stable links through root/current and supplies
latest() (authenticated Target, None on revocation, raise if offline). Components
stage(checkout, generation) and verify(generation, target) include role-specific
bindings and probes. Window.observe() returns Open, Closed or Busy; relaunch and
running take a pinned generation directory and must raise on failure. A click
handler owns preservation and exclusive access to its managed window throughout
click(). Call launched() on the first launch following an on-disk activation.
"""
from contextlib import contextmanager
from dataclasses import dataclass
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

from mac.install import install, install_lock, installed_cli


@dataclass(frozen=True)
class Target:
    generation: int
    revision: str

    def __post_init__(self):
        if (type(self.generation) is not int or not 0 < self.generation < 2**64
                or self.revision == '0' * 40
                or not re.fullmatch('[0-9a-f]{40}', self.revision)):
            raise ValueError('invalid target')


class Waiting(Exception):
    """A prerequisite probe can raise Waiting('Fork') or Waiting('Hook')."""


class RollbackFailed(Exception):
    pass


def read(path):
    return json.loads(path.read_text())


def write(path, data):
    with tempfile.NamedTemporaryFile(dir=path.parent, mode='w', delete=False) as file:
        json.dump(data, file)
        file.flush()
        os.fsync(file.fileno())
    os.replace(file.name, path)


def inventory(folder):
    files = {}
    for path in folder.rglob('*'):
        if path.is_symlink():
            raise ValueError('linked component')
        if path.is_dir() or path == folder / 'receipt.json':
            continue
        if not path.is_file():
            raise ValueError('invalid component')
        digest = hashlib.sha256()
        with path.open('rb') as file:
            for chunk in iter(lambda: file.read(1024 * 1024), b''):
                digest.update(chunk)
        files[str(path.relative_to(folder))] = [path.stat().st_mode, digest.hexdigest()]
    return files


def build(source, folder, target, components):
    with tempfile.TemporaryDirectory(dir=folder.parent) as scratch:
        checkout = Path(scratch) / 'source'
        env = {k: v for k, v in os.environ.items() if not k.startswith('GIT_')}
        env.update(DOCKET_SOURCE_SHA=target.revision, DOCKET_UPDATE_BUILD=folder.name,
                   CARGO_TARGET_DIR=str(Path(scratch) / 'target'))
        subprocess.check_call(['git', 'clone', '-qn', '--no-hardlinks', '--', source, checkout], env=env)

        def run(*args):
            return subprocess.check_output(args, cwd=checkout, env=env, text=True).strip()

        run('git', 'checkout', '-q', '--detach', target.revision)
        if run('git', 'rev-parse', 'HEAD') != target.revision:
            raise ValueError('wrong checkout')
        if sys.platform == 'darwin':
            install(folder / 'Docket.app', folder, run, checkout / 'scripts/mac/Docket.icns')
        else:
            with installed_cli(folder / 'bin/docket', run):
                pass  # Linux uses this same executable for `docket ui`.
        components.stage(checkout, folder)
        if run('git', 'rev-parse', 'HEAD') != target.revision or run('git', 'status', '--porcelain'):
            raise ValueError('checkout changed during build')
    write(folder / 'receipt.json', dict(target=vars(target), files=inventory(folder)))


class Updater:
    def __init__(self, policy_cli, root, source, latest, components, window):
        policy = json.loads(subprocess.check_output([policy_cli, 'updater', 'table', '--json']))
        if policy['version'] != 1:
            raise ValueError('incompatible updater')
        self.steps = policy['steps']
        self.root, self.source, self.latest = root, source, latest
        self.components, self.window = components, window
        if not root.is_absolute() or not source.is_absolute():
            raise ValueError('absolute local paths required')
        self.current = root / 'current'
        self.pending = root / 'pending.json'
        self.cli = Path.home() / '.cargo/bin/docket'
        self.state = 'NotEnrolled'
        self.candidate = None
        self.failure = None
        self.blocker = None
        self.retry_seconds = 0

    def step(self, event):
        self.state, effects = self.steps[f'{self.state}.{event}']
        if 'Backoff' in effects:
            self.retry_seconds = min(300, max(1, 2 * self.retry_seconds))
        elif 'Record' in effects or 'Acknowledge' in effects or 'Cancel' in effects:
            self.retry_seconds = 0
        if 'Discard' in effects or 'Cancel' in effects:
            if self.candidate is not None:
                shutil.rmtree(self.candidate)
                self.candidate = None
        return effects

    @contextmanager
    def locked(self):
        # Mac manual installs lock bin. Raw Linux `cargo install` locks the
        # live root's crate metadata. Staged Cargo writes a different root.
        if self.cli.parent.resolve() != self.cli.parent:
            raise ValueError('redirected cargo root')
        with install_lock(self.cli.parent):
            metadata = self.cli.parent.parent / '.crates.toml'
            if sys.platform == 'darwin':
                yield
                return
            fd = os.open(metadata, os.O_RDWR | os.O_CREAT | os.O_NOFOLLOW, 0o600)
            try:
                fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
                yield
            finally:
                os.close(fd)

    def bindings(self):
        links = {self.cli: self.current / 'bin/docket'}
        if sys.platform == 'darwin':
            links[Path.home() / 'Applications/Docket.app'] = self.current / 'Docket.app'
        for link, destination in links.items():
            if link.parent.resolve() != link.parent or not link.is_symlink() or link.readlink() != destination:
                raise ValueError('unsafe install binding')

    def generation(self, name):
        if name is None:
            return None
        folder = self.root / name
        if not re.fullmatch('build-[a-f0-9]{32}', name) or folder.is_symlink() or not folder.is_dir():
            raise ValueError('invalid generation')
        return folder

    def active(self):
        if self.current.is_symlink():
            return self.generation(os.readlink(self.current))
        if self.current.exists():
            raise ValueError('unmanaged current')
        return None

    def verify(self, folder, target):
        if self.generation(folder.name) != folder:
            raise ValueError('redirected generation')
        receipt = read(folder / 'receipt.json')
        if receipt['target'] != vars(target) or inventory(folder) != receipt['files']:
            raise ValueError('generation changed')
        binaries = [folder / 'bin/docket']
        if sys.platform == 'darwin':
            subprocess.check_call(['/usr/bin/codesign', '--verify', '--strict', folder / 'Docket.app'])
            binaries.append(folder / 'Docket.app/Contents/MacOS/Docket')
        for binary in binaries:
            probe = subprocess.check_output([binary, 'updater', 'identity', '--json'])
            if json.loads(probe) != dict(version=1, window=True, revision=target.revision, build=folder.name):
                raise ValueError('wrong build')
        self.components.verify(folder, target)

    def select(self, folder):
        if folder is None:
            self.current.unlink(missing_ok=True)
        else:
            link = self.root / uuid.uuid4().hex
            link.symlink_to(folder.name)
            link.replace(self.current)

    def restore(self, reopen=False):
        try:
            txn = read(self.pending)
            old = self.generation(txn['previous'])
            if self.active() not in (old, self.generation(txn['next'])):
                raise ValueError('unexpected active generation')
            self.select(old)
            if old is not None:
                self.bindings()
                self.verify(old, Target(**read(old / 'receipt.json')['target']))
                if reopen and txn['relaunch']:
                    self.window.relaunch(old)
                    self.window.running(old)
            self.pending.unlink()
        except Exception as error:
            raise RollbackFailed('rollback failed') from error

    def launched(self):
        with self.locked():
            self.validate_root()
            if self.pending.exists():
                try:
                    txn = read(self.pending)
                    folder = self.generation(txn['next'])
                    if not txn['on_disk'] or self.active() != folder:
                        raise ValueError('incomplete activation')
                    self.bindings()
                    self.verify(folder, Target(**txn['target']))
                    self.window.running(folder)
                    self.pending.unlink()
                except Exception:
                    self.restore()
                    raise

    def activate(self, effects, target):
        old = self.active()
        if 'Swap' not in effects or 'Verify' not in effects:
            raise ValueError('incompatible activation')
        folder = self.candidate
        txn = dict(previous=old.name if old else None, next=folder.name, target=vars(target),
                   relaunch='Relaunch' in effects, on_disk=False)
        write(self.pending, txn)
        self.candidate = None
        self.select(folder)
        if txn['relaunch']:
            self.window.relaunch(folder)
        self.bindings()
        if self.active() != folder:
            raise ValueError('selector changed')
        self.verify(folder, target)
        if txn['relaunch']:
            self.window.running(folder)
            self.pending.unlink()
        else:
            write(self.pending, dict(txn, on_disk=True))
        self.step('Verified')

    def poll(self):
        return self.run(False)

    def click(self):
        if self.candidate is None:
            raise ValueError('no verified candidate')
        return self.run(True)

    def run(self, click):
        self.failure = self.blocker = None
        # The local adapter returns None without polling if consent is absent.
        # A failed receipt read is retryable, including on the very first poll.
        if self.candidate is None:
            self.step('Consent' if self.state == 'NotEnrolled' else 'Poll')
        try:
            target = self.latest()
        except Exception as error:
            self.failure = (self.state, error)
            self.step('Failed')
            return self.state
        if target is None:
            self.step('Revoke')
            return self.state
        with self.locked():
            try:
                self.check(click, target)
            except RollbackFailed:
                self.step('Failed')
                raise
            except Exception as error:
                if (isinstance(error, Waiting) and error.args in [('Hook',), ('Fork',)]
                        and f'{self.state}.{error.args[0]}' in self.steps):
                    self.blocker = error.args[0]
                    self.step(self.blocker)
                else:
                    self.failure = (self.state, error)
                    if 'Restore' in self.step('Failed') and self.pending.exists():
                        self.restore(reopen=click)
            return self.state

    def validate_root(self):
        if (self.root.resolve() != self.root or self.root.stat().st_mode & 0o077
                or self.root.stat().st_uid != os.getuid() or self.pending.is_symlink()):
            raise ValueError('unsafe generation root')

    def check(self, click, target):
        self.root.mkdir(mode=0o700, parents=True, exist_ok=True)
        self.validate_root()
        self.bindings()
        if self.pending.exists() and not read(self.pending)['on_disk']:
            self.restore()
        old = self.active()
        event = 'Newer'
        if old is not None:
            installed = Target(**read(old / 'receipt.json')['target'])
            if target == installed:
                try:
                    self.verify(old, target)
                    if self.window.observe() == 'Open':
                        self.window.running(old)
                except ValueError:
                    event = 'Drift'
                else:
                    self.step('Match')
                    return
            elif target.generation <= installed.generation:
                raise ValueError('stale or conflicting target')
        if self.candidate is not None:
            staged = Target(**read(self.candidate / 'receipt.json')['target'])
            if target != staged and target.generation <= staged.generation:
                raise ValueError('stale candidate')
            if target == staged:
                self.finish(target, click)
                return
        self.stage(target, self.step(event))

    def stage(self, target, effects):
        if 'Stage' in effects:
            self.candidate = self.root / ('build-' + uuid.uuid4().hex)
            self.candidate.mkdir(mode=0o700)
            build(self.source, self.candidate, target, self.components)
            self.finish(target, False)

    def finish(self, target, click):
        self.verify(self.candidate, target)
        self.bindings()
        latest = self.latest()
        if latest is None:
            self.step('Revoke')
            return
        if latest != target:
            if latest.generation <= target.generation:
                raise ValueError('conflicting or stale recheck')
            self.stage(latest, self.step('Newer'))
            return
        observed = self.window.observe()
        if click and observed == 'Open' and self.active() is None:
            raise ValueError('no managed running generation')
        if observed == 'Closed':
            self.activate(self.step('Closed'), target)
        elif observed == 'Busy':
            self.step('Busy')
        elif observed == 'Open':
            if click:
                self.activate(self.step('Click'), target)
            elif self.state == 'Building':
                self.step('Open')
        else:
            raise ValueError('unknown window state')

"""Local executor for `docket updater table --json`. No scheduler or network.

Each worker captures one local grant. The polling adapter supplies latest()
(authenticated Target, None on revocation, raise if offline). Components
stage(checkout, generation) and verify(generation, target) include role-specific
bindings and probes. Window.observe() returns Open, Closed or Busy; relaunch and
running take a pinned generation directory (None for restored legacy entry
points) and must raise on failure. A click
handler owns preservation and exclusive access to its managed window throughout
click(). Call launched() on the first launch following an on-disk activation.
"""
from contextlib import ExitStack
from dataclasses import dataclass
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import uuid

from enrollment import consent_lock, toolchain_path, grant, identity, locked_install, read, registration, validate, write
from mac.install import installed_cli, stage_bundle
from managed import bind, check_bindings, inventory, legacy, manifest, prepare, register, rollback_bindings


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

    def __init__(self, kind, *, consumer=None, detail=None):
        super().__init__(kind)
        self.consumer, self.detail = consumer, detail


class InstallLockBusy(Exception):
    pass


class RollbackFailed(Exception):
    pass


def log_build_failure(args, detail, env, token):
    message = f'Build command failed: {shlex.join(map(str, args))}\n{detail}'
    secrets = {value for key, value in env.items() if value and re.search(
        r'TOKEN|SECRET|PASSWORD|PASSWD|CREDENTIAL|API_KEY|PRIVATE_KEY|AUTHORIZATION', key, re.I)}
    if token:
        secrets.add(token)
    for secret in sorted(secrets, key=len, reverse=True):
        message = message.replace(secret, '<redacted>')
    # Cargo and Git errors can include registry URLs or HTTP credentials.
    message = re.sub(r'(https?://)[^/\s]*@', r'\1<redacted>@', message, flags=re.I)
    message = re.sub(r'(https?://[^\s?#]+)[?#][^\s]*', r'\1?<redacted>', message, flags=re.I)
    message = re.sub(r'(\bauthorization\s*:[ \t]*)[^\r\n]*', r'\1<redacted>', message, flags=re.I)
    print(message.rstrip(), file=sys.stderr)


def build(source, folder, target, components, preflight, *, cargo, token):
    with tempfile.TemporaryDirectory(dir=folder.parent) as scratch:
        checkout = Path(scratch) / 'source'
        env = {k: v for k, v in os.environ.items() if not k.startswith('GIT_')}
        env.update(DOCKET_SOURCE_SHA=target.revision, DOCKET_UPDATE_BUILD=folder.name,
                   CARGO_TARGET_DIR=str(Path(scratch) / 'target'),
                   PATH=toolchain_path(cargo, os.environ.get('PATH', '')))

        def run(*args, cwd=checkout):
            try:
                return subprocess.run(args, cwd=cwd, env=env, text=True, errors='replace',
                                      capture_output=True, check=True).stdout.strip()
            except subprocess.CalledProcessError as error:
                log_build_failure(args, f'exit {error.returncode}\n{error.stderr}', os.environ, token)
                raise
            except OSError as error:
                log_build_failure(args, str(error), os.environ, token)
                raise

        run('git', 'clone', '-qn', '--no-hardlinks', '--', source, checkout, cwd=scratch)
        run('git', 'checkout', '-q', '--detach', target.revision)
        if run('git', 'rev-parse', 'HEAD') != target.revision:
            raise ValueError('wrong checkout')
        if preflight is not None:
            preflight.check_source(checkout)
        if sys.platform == 'darwin':
            stage_bundle(folder / 'Docket.app', folder, run, checkout / 'scripts/mac/Docket.icns', cargo=cargo)
        else:
            with installed_cli(folder / 'bin/docket', run):
                pass  # Linux uses this same executable for `docket ui`.
        components.stage(checkout, folder)
        if run('git', 'rev-parse', 'HEAD') != target.revision or run('git', 'status', '--porcelain'):
            raise ValueError('checkout changed during build')
    write(folder / 'receipt.json', dict(target=vars(target), files=inventory(folder)))


class Updater:
    def __init__(self, policy_cli, root, source, latest, components, window, *, preflight=None):
        policy = json.loads(subprocess.check_output([policy_cli, 'updater', 'table', '--json']))
        if policy['version'] != 1:
            raise ValueError('incompatible updater')
        self.steps = policy['steps']
        self.root, self.source, self.latest = root, source, latest
        self.components, self.window = components, window
        self.preflight = preflight
        if not root.is_absolute() or not source.is_absolute():
            raise ValueError('absolute local paths required')
        record = registration(root) or {}
        self.token = record.get('token')
        self.cargo = record.get('cargo', 'cargo')
        self.current = root / 'current'
        self.pending = root / 'pending.json'
        self.state = 'NotEnrolled'
        self.candidate = None
        self.failure = None
        self.blocker = None
        self.blocking_consumer = None
        self.retry_seconds = 0

    def step(self, event):
        self.state, effects = self.steps[f'{self.state}.{event}']
        if 'Backoff' in effects:
            self.retry_seconds = min(300, max(1, 2 * self.retry_seconds))
        elif 'Record' in effects or 'Acknowledge' in effects or 'Cancel' in effects:
            self.retry_seconds = 0
        if 'Discard' in effects or 'Cancel' in effects:
            if self.candidate is not None:
                if self.candidate.exists():
                    shutil.rmtree(self.candidate)
                self.candidate = None
        return effects

    def authorized(self):
        return self.token is not None and grant(self.root) == self.token

    def bindings(self):
        data = manifest(self.root)
        active = self.active()
        if active is None:
            if data['bindings'] or data['current']:
                raise ValueError('missing selector')
            return
        if active.name != data['current'] or not data['bindings'] or active.name not in data['builds']:
            raise ValueError('unmanaged selector')
        check_bindings(self.root, data['bindings'])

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
        if identity(folder / 'receipt.json') != manifest(self.root)['builds'].get(folder.name):
            raise ValueError('generation receipt changed')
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
            data = manifest(self.root)
            if txn.get('migration'):
                rollback_bindings(self.root, txn['migration'])
                data['bindings'] = None
            self.select(old)
            data['current'] = txn['previous']
            write(self.root / 'install.json', data)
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
        with locked_install():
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

    def activate(self, effects, target, migration):
        old = self.active()
        if 'Swap' not in effects or 'Verify' not in effects:
            raise ValueError('incompatible activation')
        folder = self.candidate
        txn = dict(previous=old.name if old else None, next=folder.name, target=vars(target),
                   relaunch='Relaunch' in effects, on_disk=False)
        data = manifest(self.root)
        if old is None:
            txn['migration'], content = migration
        write(self.pending, txn)
        self.candidate = None
        self.select(folder)
        if old is None:
            data['bindings'] = txn['migration']
            bind(self.root, data['bindings'], content)
        data['current'] = folder.name
        write(self.root / 'install.json', data)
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

    def load_staged(self, name):
        if not name or not self.authorized():
            return False
        try:
            self.validate_root()
            folder = self.generation(name)
            if folder is None:
                return False
            target = Target(**read(folder / 'receipt.json')['target'])
            self.verify(folder, target)
            old = self.active()
            if old is not None:
                installed = Target(**read(old / 'receipt.json')['target'])
                if target.generation <= installed.generation:
                    return False
        except (OSError, ValueError, KeyError, TypeError, subprocess.CalledProcessError):
            return False
        self.candidate = folder
        self.state = 'Ready'
        return True

    def poll(self):
        return self.run(False)

    def click(self):
        if self.candidate is None:
            raise ValueError('no verified candidate')
        return self.run(True)

    def run(self, click):
        self.failure = self.blocker = self.blocking_consumer = None
        if not self.authorized():
            self.step('Revoke')
            return self.state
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
        with ExitStack() as locks:
            try:
                locks.enter_context(locked_install())
            except BlockingIOError:
                self.failure = (self.state, InstallLockBusy('waiting for the install lock'))
                # Ready + Failed would discard the staged build without the lock.
                if self.candidate is None:
                    self.step('Failed')
                return 'Retry'
            try:
                if not self.authorized():
                    self.step('Revoke')
                else:
                    self.check(click, target)
            except RollbackFailed:
                self.step('Failed')
                raise
            except Exception as error:
                if (isinstance(error, Waiting) and error.args in [('Hook',), ('Fork',)]
                        and f'{self.state}.{error.args[0]}' in self.steps):
                    self.blocker = error.args[0]
                    self.blocking_consumer = error.consumer
                    if error.detail:
                        print(error.detail, file=sys.stderr)
                    self.step(self.blocker)
                else:
                    self.failure = (self.state, error)
                    if 'Restore' in self.step('Failed') and self.pending.exists():
                        self.restore(reopen=click)
            return self.state

    def validate_root(self):
        validate(self.root)
        if self.pending.is_symlink():
            raise ValueError('unsafe generation root')

    def check(self, click, target):
        self.root.mkdir(mode=0o700, parents=True, exist_ok=True)
        self.validate_root()
        if self.pending.exists() and not read(self.pending)['on_disk']:
            self.restore()
        self.bindings()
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
        elif sys.platform == 'darwin':
            legacy(self.root, self.source, target.revision)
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
            build(self.source, self.candidate, target, self.components, self.preflight,
                  cargo=self.cargo, token=self.token)
            register(self.candidate)
            self.finish(target, False)

    def finish(self, target, click):
        self.verify(self.candidate, target)
        self.bindings()
        latest = self.latest() if self.authorized() else None
        if latest is None:
            self.step('Revoke')
            return
        if latest != target:
            if latest.generation <= target.generation:
                raise ValueError('conflicting or stale recheck')
            if sys.platform == 'darwin' and self.active() is None:
                legacy(self.root, self.source, latest.revision)
            self.stage(latest, self.step('Newer'))
            return
        if self.preflight is not None:
            # Don't apply a new install prerequisite when verifying a running or rollback build.
            self.preflight.check_candidate(self.candidate)
        observed = self.window.observe()
        if not self.authorized():
            self.step('Revoke')
            return
        migration = None
        if self.active() is None and (observed == 'Closed' or (click and observed == 'Open')):
            migration = prepare(self.root, self.candidate, self.source, target.revision)
            if observed == 'Open' and not migration[0]['previous']:
                raise ValueError('no managed running generation')
        with consent_lock(self.root):
            if not self.authorized():
                self.step('Revoke')
            elif observed == 'Closed':
                self.activate(self.step('Closed'), target, migration)
            elif observed == 'Busy':
                self.step('Busy')
            elif observed == 'Open':
                if click:
                    self.activate(self.step('Click'), target, migration)
                elif self.state == 'Building':
                    self.step('Open')
            else:
                raise ValueError('unknown window state')

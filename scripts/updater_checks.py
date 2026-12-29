"""Run by the CLI integration suite against the actual policy export."""
import base64
from contextlib import contextmanager, redirect_stderr
import fcntl
import io
import json
import os
import pty
import plistlib
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

from enrollment import enroll, grant, review_cli, revoke, update_root
from mac.install import install_lock
from managed import bind, check_bindings, prepare, rollback_bindings
import schedule_os
from updater import RollbackFailed, Target, Updater, Waiting
from updater_hc import DesktopUnreachable, MalformedReceipt
from updater_schedule import ConsumerComponents, SchedulePoller



# Use Linux for successful fixture updates to avoid codesign and LaunchServices.
# The Mac fixtures stop at or before Cargo and never run either of those tools.
AS_PLATFORM = (
    "import os, runpy, sys; sys.platform = {platform!r}; sys.argv = sys.argv[1:]; "
    "sys.path.insert(0, os.path.dirname(sys.argv[0])); "
    "runpy.run_path(sys.argv[0], run_name='__main__')"
)
AS_LINUX = AS_PLATFORM.format(platform='linux')
AS_MAC = AS_PLATFORM.format(platform='darwin')


class Fixture(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory(prefix='update home ')
        self.addCleanup(folder.cleanup)
        self.home = Path(folder.name).resolve()
        platform = patch('updater.sys.platform', 'linux')
        platform.start()
        self.addCleanup(platform.stop)
        self.source = self.home / 'owner'
        self.source.mkdir()
        self.git('init', '-q')
        self.target = self.commit(1)
        self.active = self.home / '.local/share/docket/updater/current'
        self.cli = self.home / '.cargo/bin/docket'
        self.cli.parent.mkdir(parents=True)
        self.menu = self.home / 'data/applications/docket.desktop'
        self.tools = self.home / 'tools'
        self.tools.mkdir()
        cargo = self.tools / 'cargo'
        cargo.write_text('''#!/bin/sh
set -eu
test "$1 $2 $3 $4 $5 $7" = 'install --path crates/docket-cli --locked --root --force'
test "$(git rev-parse HEAD)" = "$DOCKET_SOURCE_SHA"
test "$(cat source)" != dirty
cat > "$6/bin/docket" <<EOF
#!/bin/sh
if [ "\\$1" = ui ]; then
    mkdir -p "\\$XDG_DATA_HOME/applications"
    echo "Exec=\\$HOME/.cargo/bin/docket ui" > "\\$XDG_DATA_HOME/applications/docket.desktop"
    exit
fi
echo '{"version":1,"window":true,"revision":"$DOCKET_SOURCE_SHA","build":"$DOCKET_UPDATE_BUILD"}'
EOF
chmod +x "$6/bin/docket"
''')
        cargo.chmod(0o755)
        env = patch.dict(os.environ, HOME=str(self.home), XDG_DATA_HOME=str(self.home / 'data'), PATH=f'{self.tools}:{os.environ["PATH"]}')
        env.start()
        self.addCleanup(env.stop)
        self.window = 'Closed'
        self.starts = []
        self.builds = []
        enroll(update_root())
        self.up = self.updater()

    def updater(self):
        return Updater(Path(os.environ['DOCKET_TEST_CLI']), update_root(), self.source,
                       lambda: self.target, self, self)

    def git(self, *args):
        return subprocess.check_output(['git', '-c', 'user.name=test', '-c', 'user.email=test@example.org',
                                        *args], cwd=self.source, text=True).strip()

    def commit(self, number):
        path = self.source / 'source'
        path.write_text(str(number))
        self.git('add', 'source')
        self.git('commit', '-qm', str(number))
        path.write_text('dirty')
        return Target(number, self.git('rev-parse', 'HEAD'))

    def stage(self, checkout, folder):
        self.builds.append(checkout)
        for component in ('skills', 'tasks'):
            (folder / component).write_bytes((checkout / 'source').read_bytes())

    def verify(self, folder, target):
        for component in ('skills', 'tasks'):
            if (folder / component).read_text() != str(target.generation):
                raise ValueError('mismatch')

    def observe(self):
        return self.window

    def relaunch(self, folder):
        self.starts.append(folder)

    def running(self, folder):
        self.assertEqual(folder, self.active.resolve())


class Rollout(Fixture):
    def install_legacy_mac(self, revision, *, cli_script=None):
        binary = self.home / 'Applications/Docket.app/Contents/MacOS/Docket'
        binary.parent.mkdir(parents=True, exist_ok=True)
        info = dict(CFBundleIdentifier='org.docketapp.Docket', CFBundleExecutable='Docket',
                    DocketManaged=True, DocketCommit=revision)
        (binary.parents[1] / 'Info.plist').write_bytes(plistlib.dumps(info))
        if cli_script is None:
            cli_script = '''#!/bin/sh
echo '{"version":1,"window":true,"revision":null,"build":null}'
'''
        for path in (binary, self.cli):
            path.write_text(cli_script)
            path.chmod(0o755)

    @contextmanager
    def fake_macos_signatures(self):
        run, check_call = subprocess.run, subprocess.check_call

        def signed_run(args, **kwargs):
            if args[0] == '/usr/bin/codesign':
                return subprocess.CompletedProcess(args, 0, stdout='', stderr='')
            return run(args, **kwargs)

        def signed_call(args, **kwargs):
            return 0 if args[0] == '/usr/bin/codesign' else check_call(args, **kwargs)

        with patch('subprocess.run', side_effect=signed_run), patch('subprocess.check_call', side_effect=signed_call):
            yield

    def mac_target(self, number):
        icon = self.source / 'scripts/mac/Docket.icns'
        icon.parent.mkdir(parents=True, exist_ok=True)
        icon.write_bytes(b'fixture icon')
        self.git('add', 'scripts/mac/Docket.icns')
        return self.commit(number)

    def test_mac_refuses_ancestor_even_when_installed_cli_was_reviewed(self):
        older = self.mac_target(2)
        newer = self.commit(3)
        self.install_legacy_mac(newer.revision)
        revoke(update_root())
        enroll(update_root(), review_cli())
        self.target = older
        with patch('sys.platform', 'darwin'), self.fake_macos_signatures():
            updater = self.updater()
            self.assertEqual(updater.poll(), 'Retry')
        step, error = updater.failure
        self.assertEqual(step, 'Checking', error)
        self.assertIn(newer.revision, str(error))
        self.assertIn(older.revision, str(error))
        self.assertFalse(self.active.exists())
        self.assertFalse(self.builds)

    def test_mac_accepts_a_descendant_of_the_reviewed_install(self):
        installed = self.mac_target(2)
        self.install_legacy_mac(installed.revision)
        revoke(update_root())
        enroll(update_root(), review_cli())
        self.target = self.commit(3)
        with patch('sys.platform', 'darwin'), self.fake_macos_signatures():
            updater = self.updater()
            self.assertEqual(updater.poll(), 'Current', updater.failure)
        self.assertTrue(self.active.is_symlink())
        self.assertEqual(json.loads((self.active / 'receipt.json').read_text())['target']['revision'],
                         self.target.revision)

    def test_mac_refuses_when_installed_history_is_unavailable(self):
        self.target = self.mac_target(2)
        unknown = 'f' * 40
        self.install_legacy_mac(unknown)
        revoke(update_root())
        enroll(update_root(), review_cli())
        with patch('sys.platform', 'darwin'), self.fake_macos_signatures():
            updater = self.updater()
            self.assertEqual(updater.poll(), 'Retry')
        error = str(updater.failure[1])
        self.assertIn(f'Cannot verify update history from installed {unknown} to target {self.target.revision}', error)
        self.assertFalse(self.builds)
        self.assertFalse(self.active.exists())

    def test_mac_reports_a_hand_install_once_without_running_or_replacing_it(self):
        older = self.mac_target(2)
        self.install_legacy_mac(older.revision)
        root = update_root()
        revoke(root)
        enroll(root, review_cli(), desktop=dict(name='studio', id='studio-7'), alias='fixture-viewer',
               cargo=self.tools / 'cargo')
        newer = self.commit(3)
        self.install_legacy_mac(newer.revision, cli_script='#!/bin/sh\ntouch "$HOME/unreviewed-ran"\nexit 91\n')
        self.git('branch', '-M', 'main')
        received = []
        original = self.cli.read_bytes()
        def poll(receipt_reader):
            poller = SchedulePoller(Path(os.environ['DOCKET_TEST_CLI']), root, self.source, self, self,
                                    receipt_reader=receipt_reader, platform='darwin', os_runner=lambda _argv: None,
                                    checkin_sender=lambda _desktop, report: received.append(report))
            return poller.trigger('timer')

        def offline(_desktop):
            raise DesktopUnreachable('fixture offline')

        with patch('sys.platform', 'darwin'), self.fake_macos_signatures(), redirect_stderr(io.StringIO()) as log:
            for reader in (lambda _desktop: older, offline, lambda _desktop: older):
                if reader is offline:
                    self.assertEqual(poll(reader), 'Offline')
                    script = Path(__file__).with_name('updater_schedule.py')
                    result = subprocess.run([sys.executable, '-c', AS_MAC, script, '--trigger', 'timer',
                                             '--hc', self.home / 'absent-hc'], capture_output=True, text=True,
                                            timeout=10)
                    self.assertEqual(result.returncode, 0, result.stderr)
                    self.assertIn('Herdr executable not found', result.stderr)
                    continue
                self.assertEqual(poll(reader), 'Scheduled')
                status = json.loads((root / 'schedule-status.json').read_text())
                self.assertEqual(status['status'], 'hand install')
                self.assertNotIn('failure_stage', status)
                for text in ('scripts/bootstrap --revoke', 'enroll again', newer.revision, older.revision):
                    self.assertIn(text, status['last_error'])
        self.assertEqual(log.getvalue().count('scripts/bootstrap --revoke'), 1)
        self.assertEqual(received, [])
        self.assertFalse(self.builds)
        self.assertFalse((self.home / 'unreviewed-ran').exists())
        self.assertEqual(self.cli.read_bytes(), original)
        self.assertFalse(self.active.exists())

    def test_first_verified_activation_and_legacy_rollback(self):
        legacy = '''#!/bin/sh
echo '{"version":1,"window":true,"revision":null,"build":null}'
'''
        self.cli.write_text(legacy)
        self.cli.chmod(0o755)
        revoke(self.up.root)
        enroll(self.up.root, review_cli())
        self.up = self.updater()
        self.window = 'Open'
        self.assertEqual(self.up.poll(), 'Ready')
        self.assertEqual(self.cli.read_text(), legacy)
        self.assertFalse(self.menu.exists())
        self.window = 'Closed'
        self.assertEqual(self.up.poll(), 'Current')
        self.assertEqual(self.cli.readlink(), self.active / 'bin/docket')
        self.assertIn(str(self.cli), self.menu.read_text())
        with patch.object(self, 'running', side_effect=ValueError('wrong launch')):
            with self.assertRaisesRegex(ValueError, 'wrong launch'):
                self.updater().launched()
        self.assertFalse(self.cli.is_symlink())
        self.assertEqual(self.cli.read_text(), legacy)
        self.assertFalse(self.menu.exists())

    def test_mac_migration_checks_the_pair_and_restores_it(self):
        binary = self.home / 'Applications/Docket.app/Contents/MacOS/Docket'
        binary.parent.mkdir(parents=True)
        plist = binary.parents[1] / 'Info.plist'
        info = dict(CFBundleIdentifier='org.docketapp.Docket', CFBundleExecutable='Docket',
                    DocketManaged=True, DocketCommit=self.target.revision)
        plist.write_bytes(plistlib.dumps(info))
        for path in (binary, self.cli):
            path.write_text('''#!/bin/sh
echo '{"version":1,"window":true,"revision":null,"build":null}'
''')
            path.chmod(0o755)
        root = self.up.root
        revoke(root)
        enroll(root, review_cli())
        execute = subprocess.run

        def signed(args, **kwargs):
            if args[0] == '/usr/bin/codesign':
                self.assertEqual(args[1:], ['--verify', '--strict', binary.parents[2]])
                return subprocess.CompletedProcess(args, 0)
            return execute(args, **kwargs)

        with patch('sys.platform', 'darwin'), patch('subprocess.run', side_effect=signed):
            plan, content = prepare(root, root / 'candidate', self.source, self.target.revision)
            bind(root, plan, content)
            check_bindings(root, plan)
            self.assertEqual(binary.parents[2].readlink(), self.active / 'Docket.app')
            rollback_bindings(root, plan)
            self.assertFalse(self.cli.is_symlink())
            self.assertEqual(binary.read_bytes(), self.cli.read_bytes())
            plist.write_bytes(plistlib.dumps(dict(info, CFBundleIdentifier='another')))
            with self.assertRaisesRegex(ValueError, 'Unmanaged install at .*Docket.app'):
                prepare(root, root / 'candidate', self.source, self.target.revision)
            self.assertFalse(self.cli.is_symlink())

    def test_unmanaged_collision(self):
        self.cli.write_text('other')
        self.assertEqual(self.up.poll(), 'Retry')
        self.assertIn(f'Unmanaged install at {self.cli}', str(self.up.failure[1]))
        self.assertEqual(self.cli.read_text(), 'other')
        self.assertFalse(self.active.is_symlink())

    def remove(self, answer='remove'):
        master, slave = pty.openpty()
        try:
            os.write(master, (answer + '\n').encode())
            return subprocess.run([Path(__file__).with_name('bootstrap'), '--remove'],
                                  stdin=slave, text=True, capture_output=True, timeout=5,
                                  env=dict(os.environ, XDG_RUNTIME_DIR=str(self.home / 'runtime')))
        finally:
            os.close(master)
            os.close(slave)

    @unittest.skipUnless(os.uname().sysname == 'Linux', 'Linux installer fixture')
    def test_remove_confirms_then_revokes_and_removes_only_owned_outputs(self):
        self.assertEqual(self.up.poll(), 'Current')
        active = self.active.resolve()
        other = self.up.root / ('build-' + '1' * 32)
        other.mkdir()
        self.assertNotEqual(self.remove('no').returncode, 0)
        self.assertIsNotNone(grant(self.up.root))
        self.assertTrue(self.cli.is_file())
        with install_lock(self.cli.parent):
            self.assertNotEqual(self.remove().returncode, 0)
            self.assertIsNone(grant(self.up.root))
            self.assertTrue(self.cli.is_file())
        result = self.remove()
        self.assertEqual(result.returncode, 0, result.stderr)
        for path in (self.cli, self.menu, active, self.active, self.up.pending, self.up.root / 'install.json'):
            self.assertIn(str(path), result.stdout)
            self.assertFalse(path.exists() or path.is_symlink(), path)
        self.assertTrue(other.exists())
        self.assertTrue(self.source.is_dir())
        self.assertEqual(self.remove().returncode, 0)

    @unittest.skipUnless(os.uname().sysname == 'Linux', 'Linux installer fixture')
    def test_remove_keeps_modified_outputs(self):
        self.assertEqual(self.up.poll(), 'Current')
        active = self.active.resolve()
        (active / 'skills').write_text('edited')
        self.menu.write_text('edited')
        self.cli.unlink()
        self.cli.symlink_to(self.source)
        result = self.remove()
        self.assertIsNone(grant(self.up.root))
        self.assertIn('Keep for review', result.stdout)
        self.assertEqual(self.cli.readlink(), self.source)
        self.assertEqual(self.menu.read_text(), 'edited')
        self.assertEqual((active / 'skills').read_text(), 'edited')

    @unittest.skipUnless(os.uname().sysname == 'Linux', 'Linux installer fixture')
    def test_remove_keeps_new_directories(self):
        self.assertEqual(self.up.poll(), 'Current')
        active = self.active.resolve()
        extra = active / 'private'
        extra.mkdir()
        result = self.remove()
        self.assertTrue(extra.is_dir(), result.stdout)
        self.assertIn(f'Keep for review: {active}', result.stdout)

    def test_ready_receipt_cannot_redefine_owned_files(self):
        self.window = 'Open'
        self.assertEqual(self.up.poll(), 'Ready')
        folder = self.up.candidate
        receipt = folder / 'receipt.json'
        receipt.write_bytes(receipt.read_bytes() + b' ')
        self.window = 'Closed'
        self.assertEqual(self.up.poll(), 'Retry')
        self.assertFalse(self.active.is_symlink())

    def test_failed_build_and_failed_relaunch(self):
        self.assertEqual(self.up.poll(), 'Current')
        old = self.active.resolve()
        self.window = 'Open'
        self.up.launched()
        self.target = self.commit(2)
        with patch.object(self, 'stage', side_effect=OSError('failed build')):
            self.assertEqual(self.up.poll(), 'Retry')
            self.assertEqual(self.up.failure[0], 'Building')
        self.assertEqual(self.active.resolve(), old)
        self.assertEqual(self.up.poll(), 'Ready')
        candidate = self.up.candidate
        with patch.object(self, 'running', side_effect=[ValueError('wrong running build'), None]):
            self.assertEqual(self.up.click(), 'Retry')
        self.assertEqual(self.starts, [candidate, old])
        self.assertEqual(self.active.resolve(), old)
        self.assertEqual(self.cli.resolve(), old / 'bin/docket')
        self.assertEqual((self.active / 'tasks').read_text(), '1')
        self.assertEqual((self.active / 'skills').read_text(), '1')
        self.assertEqual(self.up.poll(), 'Ready')
        with patch.object(self, 'running', side_effect=ValueError('still broken')):
            with self.assertRaises(RollbackFailed):
                self.up.click()
        self.assertTrue(self.up.pending.exists())

    def test_closed_verifies_next_launch_after_restart(self):
        self.assertEqual(self.up.poll(), 'Current')
        old = self.active.resolve()
        self.target = self.commit(2)
        self.window = 'Open'
        self.up.launched()
        self.assertEqual(self.up.poll(), 'Ready')
        self.window = 'Closed'
        self.assertEqual(self.up.poll(), 'Current')
        self.assertNotEqual(self.active.resolve(), old)
        with patch.object(self, 'running', side_effect=ValueError('wrong launch')):
            with self.assertRaisesRegex(ValueError, 'wrong launch'):
                self.updater().launched()
        self.assertEqual(self.active.resolve(), old)
        self.assertFalse(self.starts)

    def test_superseded_busy_and_revoked(self):
        self.assertEqual(self.up.poll(), 'Current')
        old = self.active.resolve()
        second = self.commit(2)
        self.target = self.commit(3)
        with patch.object(self.up, 'latest', side_effect=[second, self.target]):
            self.assertEqual(self.up.poll(), 'Checking')
        self.window = 'Busy'
        self.assertEqual(self.up.poll(), 'Checking')
        self.window = 'Open'
        self.up.launched()
        self.assertEqual(self.up.poll(), 'Ready')
        self.target = self.commit(4)
        self.assertEqual(self.up.click(), 'Ready')
        self.window = 'Busy'
        self.assertEqual(self.up.click(), 'Ready')
        with patch.object(self.up, 'latest', side_effect=[self.target, None]):
            self.assertEqual(self.up.click(), 'NotEnrolled')
        self.assertFalse(self.starts)
        self.assertEqual(self.active.resolve(), old)
        self.assertIsNone(self.up.candidate)

    def test_local_revocation_during_build_and_after_ready(self):
        def cancel(*args):
            revoke(self.up.root)
            enroll(self.up.root)
        with patch.object(self, 'verify', side_effect=cancel):
            self.assertEqual(self.up.poll(), 'NotEnrolled')
        self.assertFalse(self.active.is_symlink())
        self.up = self.updater()
        self.window = 'Open'
        self.assertEqual(self.up.poll(), 'Ready')
        revoke(self.up.root)
        with patch.object(self.up, 'latest') as fetch:
            self.assertEqual(self.up.click(), 'NotEnrolled')
            fetch.assert_not_called()
        self.assertFalse(self.active.is_symlink())
        enroll(self.up.root)
        self.window = 'Closed'
        with patch.object(self, 'observe', side_effect=lambda: (revoke(update_root()), 'Closed')[1]):
            self.assertEqual(self.updater().poll(), 'NotEnrolled')
        self.assertFalse(self.active.is_symlink())

    def test_unenrolled_and_manual_cargo_lock(self):
        metadata = self.home / '.cargo/.crates.toml'
        with patch.object(self.up, 'latest', return_value=None):
            self.assertEqual(self.up.poll(), 'NotEnrolled')
        self.assertFalse(metadata.exists())
        self.assertFalse(self.active.is_symlink())
        with metadata.open('w') as file:
            fcntl.flock(file, fcntl.LOCK_EX)
            self.assertEqual(self.up.poll(), 'Retry')
            self.assertEqual(str(self.up.failure[1]), 'waiting for the install lock')
            self.assertEqual(self.up.retry_seconds, 1)
            self.assertFalse(self.builds)
        self.assertEqual(self.up.poll(), 'Current')
        self.assertIsNone(self.up.failure)
        self.assertEqual(self.up.retry_seconds, 0)

    def test_retry_offline_and_repair_drift(self):
        self.assertEqual(self.up.poll(), 'Current')
        old = self.active.resolve()
        with patch.object(self.up, 'latest', side_effect=OSError('offline')):
            for seconds in [1, 2, 4, 8, 16, 32, 64, 128, 256, 300, 300]:
                self.assertEqual(self.up.poll(), 'Retry')
                self.assertEqual(self.up.retry_seconds, seconds)
        self.assertEqual(self.active.resolve(), old)
        (self.active / 'tasks').write_text('drift')
        self.assertEqual(self.up.poll(), 'Current')
        self.assertEqual(self.up.retry_seconds, 0)
        self.assertNotEqual(self.active.resolve(), old)
        self.verify(self.active, self.target)

    def test_prerequisite_and_binding_fail_closed(self):
        for blocker in ('Hook', 'Fork'):
            with patch.object(self, 'verify', side_effect=Waiting(blocker)):
                self.assertEqual(self.up.poll(), 'Waiting')
                self.assertEqual(self.up.blocker, blocker)
        self.window = 'Open'
        self.assertEqual(self.up.poll(), 'Ready')
        (self.up.candidate / 'skills').write_text('changed')
        self.assertEqual(self.up.click(), 'Retry')
        self.assertEqual(self.up.poll(), 'Ready')
        self.cli.write_text('unmanaged')
        self.assertEqual(self.up.click(), 'Retry')
        self.assertFalse(self.active.exists())
        self.assertEqual(self.cli.read_text(), 'unmanaged')

    def test_interrupted_selection_recovers_before_retry(self):
        self.assertEqual(self.up.poll(), 'Current')
        old = self.active.resolve()
        self.target = self.commit(2)
        with patch.object(self.up, 'verify', side_effect=[None, KeyboardInterrupt]):
            with self.assertRaises(KeyboardInterrupt):
                self.up.poll()
        self.assertNotEqual(self.active.resolve(), old)
        retry = self.updater()
        with patch.object(self, 'stage', side_effect=ValueError('build failed')):
            self.assertEqual(retry.poll(), 'Retry')
        self.assertEqual(self.active.resolve(), old)
        self.assertFalse(self.starts)

    def test_ready_target_changes_during_preflight(self):
        self.assertEqual(self.up.poll(), 'Current')
        old = self.active.resolve()
        self.window = 'Open'
        self.up.launched()
        self.target = self.commit(2)
        self.assertEqual(self.up.poll(), 'Ready')
        third = self.commit(3)
        with patch.object(self.up, 'latest', side_effect=[self.target, third, third]):
            self.assertEqual(self.up.click(), 'Ready')
        self.assertFalse(self.starts)
        self.assertEqual(self.active.resolve(), old)
        self.verify(self.up.candidate, third)
        with patch.object(self.up, 'latest', return_value=third), \
             patch.object(self, 'verify', side_effect=Waiting('Hook')):
            self.assertEqual(self.up.poll(), 'Waiting')
        self.assertIsNone(self.up.candidate)

    def test_wait_for_click_and_no_duplicate(self):
        self.assertEqual(self.up.poll(), 'Current')
        old = self.active.resolve()
        self.assertFalse(self.starts)
        self.assertEqual(self.up.poll(), 'Current')
        self.assertEqual(len(self.builds), 1)
        self.window = 'Open'
        self.up.launched()
        self.target = self.commit(2)
        self.assertEqual(self.up.poll(), 'Ready')
        self.assertEqual(self.active.resolve(), old)
        self.assertFalse(self.starts)
        self.assertEqual(self.up.click(), 'Current')
        self.assertEqual(self.starts, [self.active.resolve()])
        self.verify(self.active, self.target)
        self.assertEqual(self.cli.resolve(), self.active.resolve() / 'bin/docket')
        self.assertEqual((self.source / 'source').read_text(), 'dirty')
        self.assertTrue(all(not path.exists() for path in self.builds))


class ScheduleRollout(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory(prefix='schedule home ')
        self.addCleanup(folder.cleanup)
        self.home = Path(folder.name).resolve()
        platform = patch('updater.sys.platform', 'linux')
        platform.start()
        self.addCleanup(platform.stop)
        self.source = self.home / 'official-source'
        self.source.mkdir()
        self.git('init', '-q', '-b', 'main')
        contract_path = Path('crates/docket-core/src/consumer_contract.json')
        contract = self.source / contract_path
        contract.parent.mkdir(parents=True)
        contract.write_bytes((Path(__file__).resolve().parent.parent / contract_path).read_bytes())
        self.contract_version = json.loads(contract.read_bytes())['version']
        self.git('add', str(contract_path))
        self.declarations = self.home / '.config/docket/consumer-contract'
        self.declarations.mkdir(parents=True)
        (self.declarations / 'guard-hook.json').write_text(json.dumps(dict(version=self.contract_version)))
        self.rev1 = self.commit_on('main', 1)
        self.git('checkout', '-q', '-b', 'integration')
        self.rev2 = self.commit_on('integration', 2)
        self.rev3 = self.commit_on('integration', 3)
        self.git('checkout', '-q', 'main')
        self.active = self.home / '.local/share/docket/updater/current'
        self.cli = self.home / '.cargo/bin/docket'
        self.cli.parent.mkdir(parents=True)
        self.tools = self.home / 'tools'
        self.tools.mkdir()
        cargo = self.tools / 'cargo'
        rustc = self.tools / 'rustc'
        rustc.write_text('#!/bin/sh\necho rustc 1.0\n')
        rustc.chmod(0o700)
        cargo.write_text('''#!/bin/sh
set -eu
test "${1:-}" = --version && exit 0
test "$1 $2 $3 $4 $5 $7" = 'install --path crates/docket-cli --locked --root --force'
test "$(git rev-parse HEAD)" = "$DOCKET_SOURCE_SHA"
cat > "$6/bin/docket" <<EOF
#!/bin/sh
if [ "\\$1" = ui ]; then
    mkdir -p "\\$XDG_DATA_HOME/applications"
    echo "Exec=\\$HOME/.cargo/bin/docket ui" > "\\$XDG_DATA_HOME/applications/docket.desktop"
    exit
fi
echo '{"version":1,"window":true,"revision":"$DOCKET_SOURCE_SHA","build":"$DOCKET_UPDATE_BUILD"}'
EOF
chmod +x "$6/bin/docket"
''')
        cargo.chmod(0o755)
        self.hc_state = self.home / 'hc-state.json'
        self.hc_log = self.home / 'hc-log.jsonl'
        self.hc = self.tools / 'hc'
        self.hc.write_text(f'''#!{sys.executable}
import json, sys
from pathlib import Path
args = sys.argv[1:]
with Path({str(self.hc_log)!r}).open('a') as log:
    log.write(json.dumps(args) + '\\n')
state = json.loads(Path({str(self.hc_state)!r}).read_text())
if state.get('fail_ls') and args[:2] == ['machine', 'ls']:
    sys.exit(1)
if args == ['machine', 'ls', '--json']:
    print(json.dumps(dict(machines=state['machines'])))
    sys.exit(0)
if args[:3] == ['exec', '--on', state['expect_on']]:
    if args[3:] == ['-i', '--json', '--timeout', '15', '--', 'docket', 'updater', 'check-in', '--json']:
        if 'checkin' not in state:
            sys.exit(2)
        import base64, os, subprocess
        cli, data_home = state['checkin']
        proc = subprocess.run([cli, 'updater', 'check-in', '--json'], input=sys.stdin.buffer.read(),
                              capture_output=True, env=dict(os.environ, XDG_DATA_HOME=data_home))
        print(json.dumps(dict(code=proc.returncode, signal=None, timed_out=False, truncated=False,
                              stdout=base64.b64encode(proc.stdout).decode(),
                              stderr=base64.b64encode(proc.stderr).decode())))
        sys.exit(0)
    assert args[3:] == ['--json', '--timeout', '15', '--', 'docket', 'install-receipt', '--json'], args
    reply = state['exec_reply']
    if isinstance(reply, list):
        item = reply.pop(0) if len(reply) > 1 else reply[0]
        Path({str(self.hc_state)!r}).write_text(json.dumps(state))
        reply = item
    print(json.dumps(reply))
    sys.exit(0)
sys.exit(2)
''')
        self.hc.chmod(0o755)
        env = patch.dict(
            os.environ,
            HOME=str(self.home),
            XDG_DATA_HOME=str(self.home / 'data'),
            XDG_CONFIG_HOME=str(self.home / 'config'),
            XDG_RUNTIME_DIR=str(self.home / 'runtime'),
            PATH=f'{self.tools}:{os.environ["PATH"]}',
        )
        env.start()
        self.addCleanup(env.stop)
        self.desktop = dict(name='desktop', id='desk-42')
        self.window = 'Closed'
        self.starts = []
        self.builds = []
        self.os_cmds = []
        enroll(update_root(), desktop=self.desktop, alias='fixture-viewer')
        self.set_desktop(receipt=dict(version=1, generation=1, source_sha=self.rev1))
        self.poller = self.make_poller()

    def make_poller(self):
        return SchedulePoller(
            Path(os.environ['DOCKET_TEST_CLI']), update_root(), self.source,
            self, self, hc=str(self.hc),
            integration_refs=('refs/heads/main', 'refs/heads/integration'),
            platform='linux', os_runner=self.os_cmds.append,
        )

    def git(self, *args):
        return subprocess.check_output(
            ['git', '-c', 'user.name=test', '-c', 'user.email=test@example.org', *args],
            cwd=self.source, text=True,
        ).strip()

    def commit_on(self, branch, number):
        current = self.git('symbolic-ref', '--short', 'HEAD')
        if current != branch:
            self.git('checkout', '-q', branch)
        (self.source / 'source').write_text(f'{branch}-{number}')
        self.git('add', 'source')
        self.git('commit', '-qm', f'commit {branch} {number}')
        return self.git('rev-parse', 'HEAD')

    def set_desktop(self, *, state='connected', machine_id='desk-42', receipt=None,
                    raw_stdout=None, code=0, timed_out=False, fail_ls=False, receipts=None):
        def reply(stdout):
            return dict(code=code, signal=15 if timed_out else None, timed_out=timed_out,
                        truncated=False, stdout=base64.b64encode(stdout.encode('utf-8')).decode('ascii'),
                        stderr='')

        if receipts is not None:
            exec_reply = [reply(json.dumps(item)) for item in receipts]
        else:
            exec_reply = reply(raw_stdout if raw_stdout is not None else json.dumps(receipt))
        payload = dict(
            fail_ls=fail_ls,
            expect_on='desktop',
            machines=[dict(name='desktop', id=machine_id, state=state)],
            exec_reply=exec_reply,
        )
        self.hc_state.write_text(json.dumps(payload))

    def stage(self, checkout, folder):
        self.builds.append(folder)

    def verify(self, folder, target):
        pass

    def observe(self):
        return self.window

    def relaunch(self, folder):
        self.starts.append(folder)

    def running(self, folder):
        pass

    def installed_target(self):
        return Target(**json.loads((self.active.resolve() / 'receipt.json').read_text())['target'])

    def test_busy_install_lock_preserves_the_ready_build_for_the_next_poll(self):
        self.assertEqual(self.poller.trigger('Timer'), 'Scheduled')
        self.window = 'Open'
        self.set_desktop(receipt=dict(version=1, generation=2, source_sha=self.rev2))
        self.assertEqual(self.poller.trigger('Wake'), 'Scheduled')
        path = update_root() / 'schedule-status.json'
        ready = json.loads(path.read_text())
        self.assertEqual(ready['status'], 'ready')
        log_before = self.hc_log.read_text()

        with install_lock(self.cli.parent):
            self.assertEqual(self.make_poller().trigger('Wake'), 'Scheduled')
        waiting = json.loads(path.read_text())
        self.assertEqual(waiting, dict(ready, last_error='waiting for the install lock'))
        self.assertNotIn('check-in', self.hc_log.read_text()[len(log_before):])
        self.assertEqual(self.installed_target(), Target(1, self.rev1))

        self.window = 'Closed'
        self.assertEqual(self.make_poller().trigger('Timer'), 'Scheduled')
        self.assertEqual(self.installed_target(), Target(2, self.rev2))
        self.assertEqual(len(self.builds), 2)
        self.assertEqual(json.loads(path.read_text())['status'], 'current')

    def test_triggers_and_same_receipt_without_window_relaunch(self):
        self.assertEqual(self.poller.trigger('Login'), 'Scheduled')
        self.assertEqual(self.installed_target(), Target(1, self.rev1))
        self.assertEqual(len(self.builds), 1)
        self.assertEqual(self.starts, [])

        # Same receipt on Timer does not rebuild.
        self.assertEqual(self.poller.trigger('Timer'), 'Scheduled')
        self.assertEqual(len(self.builds), 1)
        self.assertEqual(self.poller.worker.state, 'Current')

        # Newer receipt on Wake activates on disk while window is closed.
        self.set_desktop(receipt=dict(version=1, generation=2, source_sha=self.rev2))
        self.assertEqual(self.poller.trigger('Wake'), 'Scheduled')
        self.assertEqual(self.installed_target(), Target(2, self.rev2))
        self.assertEqual(len(self.builds), 2)
        self.assertEqual(self.starts, [])

        # Open window on Reconnect stages to Ready and never relaunches.
        self.window = 'Open'
        self.poller.worker.launched()
        self.set_desktop(receipt=dict(version=1, generation=3, source_sha=self.rev3))
        self.assertEqual(self.poller.trigger('Reconnect'), 'Scheduled')
        self.assertEqual(self.poller.worker.state, 'Ready')
        self.assertEqual(self.installed_target(), Target(2, self.rev2))
        self.assertEqual(self.starts, [])

    def test_older_replayed_and_conflicting_receipts_rejected(self):
        self.set_desktop(receipt=dict(version=1, generation=2, source_sha=self.rev2))
        self.assertEqual(self.poller.trigger('Login'), 'Scheduled')
        self.assertEqual(self.installed_target(), Target(2, self.rev2))
        self.assertEqual(len(self.builds), 1)

        # Older / replayed generation is rejected.
        self.set_desktop(receipt=dict(version=1, generation=1, source_sha=self.rev1))
        self.assertEqual(self.poller.trigger('Timer'), 'Scheduled')
        self.assertEqual(self.poller.status, 'replayed')
        self.assertEqual(self.installed_target(), Target(2, self.rev2))
        self.assertEqual(len(self.builds), 1)

        # Same generation with conflicting SHA is rejected.
        self.set_desktop(receipt=dict(version=1, generation=2, source_sha=self.rev3))
        self.assertEqual(self.poller.trigger('Timer'), 'Scheduled')
        self.assertEqual(self.poller.status, 'replayed')
        self.assertEqual(self.installed_target(), Target(2, self.rev2))
        self.assertEqual(len(self.builds), 1)

        # Deliberate desktop rollback uses a new generation (3) with rev1 and is accepted.
        self.set_desktop(receipt=dict(version=1, generation=3, source_sha=self.rev1))
        self.assertEqual(self.poller.trigger('Timer'), 'Scheduled')
        self.assertEqual(self.installed_target(), Target(3, self.rev1))
        self.assertEqual(len(self.builds), 2)

    def test_malformed_and_injected_fields_rejected(self):
        self.assertEqual(self.poller.trigger('Login'), 'Scheduled')
        self.assertEqual(self.installed_target(), Target(1, self.rev1))

        bad_payloads = [
            'not json',
            '[]',
            json.dumps(dict(version=1, generation=2)),
            json.dumps(dict(version=1, generation=2, source_sha=self.rev2, url='https://evil.example/repo')),
            json.dumps(dict(version=1, generation=2, source_sha=self.rev2, command='rm -rf /')),
            json.dumps(dict(version=1, generation=2, source_sha=self.rev2, path='/tmp/evil')),
            json.dumps(dict(version=True, generation=2, source_sha=self.rev2)),
            json.dumps(dict(version=1, generation=0, source_sha=self.rev2)),
            json.dumps(dict(version=1, generation=True, source_sha=self.rev2)),
            json.dumps(dict(version=1, generation=2, source_sha='0' * 40)),
            json.dumps(dict(version=1, generation=2, source_sha=self.rev2.upper())),
        ]
        for raw in bad_payloads:
            self.set_desktop(raw_stdout=raw)
            self.assertEqual(self.poller.trigger('Timer'), 'Scheduled', raw)
            self.assertEqual(self.poller.status, 'rejected', raw)
            self.assertEqual(self.installed_target(), Target(1, self.rev1))
        self.assertEqual(len(self.builds), 1)

    def test_invalid_herdr_encoding_rejects_receipt_without_marking_desktop_offline(self):
        state = json.loads(self.hc_state.read_text())
        state['exec_reply']['stdout'] = 'not base64!'
        self.hc_state.write_text(json.dumps(state))

        self.assertEqual(self.poller.trigger('Timer'), 'Scheduled')
        self.assertEqual(self.poller.status, 'rejected')
        self.assertIsInstance(self.poller.last_error, MalformedReceipt)
        self.assertFalse(self.active.exists())

    def test_unknown_receipt_format_stops_activation_and_reports_incompatible(self):
        self.assertEqual(self.poller.trigger('Login'), 'Scheduled')
        self.assertEqual(self.installed_target(), Target(1, self.rev1))

        # Unknown receipt version (even with new fields) stops activation.
        self.set_desktop(receipt=dict(version=2, generation=2, source_sha=self.rev2, extra=True))
        self.assertEqual(self.poller.trigger('Timer'), 'Incompatible')
        self.assertEqual(self.poller.status, 'incompatible updater')
        self.assertEqual(self.installed_target(), Target(1, self.rev1))
        self.assertEqual(len(self.builds), 1)

        # Mid-build switch to unknown version stops activation before swap.
        self.set_desktop(receipts=[
            dict(version=1, generation=2, source_sha=self.rev2),
            dict(version=2, generation=3, source_sha=self.rev3),
        ])
        self.assertEqual(self.poller.trigger('Timer'), 'Incompatible')
        self.assertEqual(self.poller.status, 'incompatible updater')
        self.assertEqual(self.installed_target(), Target(1, self.rev1))
        self.assertIsNone(self.poller.worker.candidate)

    def test_unverified_sha_not_in_published_integration_history_rejected(self):
        self.assertEqual(self.poller.trigger('Login'), 'Scheduled')
        self.git('checkout', '-q', '-b', 'unmerged-feature', 'main')
        unmerged_rev = self.commit_on('unmerged-feature', 99)
        self.git('checkout', '-q', 'main')

        self.set_desktop(receipt=dict(version=1, generation=2, source_sha=unmerged_rev))
        self.assertEqual(self.poller.trigger('Timer'), 'Scheduled')
        self.assertEqual(self.poller.status, 'rejected')
        status_path = update_root() / 'schedule-status.json'
        self.assertEqual(json.loads(status_path.read_text()).get('last_error'),
                         'revision not in published integration history')
        self.assertEqual(self.installed_target(), Target(1, self.rev1))
        self.assertEqual(len(self.builds), 1)

        # Because unmerged gen 2 was rejected, a later valid gen 2 is still accepted.
        self.set_desktop(receipt=dict(version=1, generation=2, source_sha=self.rev2))
        self.assertEqual(self.poller.trigger('Timer'), 'Scheduled')
        self.assertEqual(self.installed_target(), Target(2, self.rev2))
        self.assertNotIn('last_error', json.loads(status_path.read_text()))

    def test_desktop_identity_pinning_rejects_retargeted_alias(self):
        self.set_desktop(machine_id='evil-99', receipt=dict(version=1, generation=1, source_sha=self.rev1))
        self.assertEqual(self.poller.trigger('Timer'), 'Scheduled')
        self.assertEqual(self.poller.status, 'rejected')
        self.assertFalse(self.active.exists())
        calls = [json.loads(line) for line in self.hc_log.read_text().splitlines()]
        self.assertTrue(all(call[0] != 'exec' for call in calls))

    def test_offline_keeps_last_working_and_catches_up_across_two_installs(self):
        self.assertEqual(self.poller.trigger('Login'), 'Scheduled')
        self.assertEqual(self.installed_target(), Target(1, self.rev1))
        self.assertEqual(len(self.builds), 1)

        # Offline while desktop advances through generation 2 and generation 3.
        self.set_desktop(state='disconnected', receipt=dict(version=1, generation=2, source_sha=self.rev2))
        self.assertEqual(self.poller.trigger('Timer'), 'Offline')
        self.assertEqual(self.poller.status, 'offline')
        self.assertEqual(self.installed_target(), Target(1, self.rev1))
        self.assertEqual(len(self.builds), 1)

        # Reconnect directly to generation 3: converges on latest, skips generation 2.
        self.set_desktop(state='connected', receipt=dict(version=1, generation=3, source_sha=self.rev3))
        self.assertEqual(self.poller.trigger('Reconnect'), 'Scheduled')
        self.assertEqual(self.installed_target(), Target(3, self.rev3))
        self.assertEqual(len(self.builds), 2)

    def test_grant_absence_withdraws_job_and_new_token_starts_fresh_worker(self):
        self.assertEqual(self.poller.sync(), 'Scheduled')
        first_worker = self.poller.worker
        first_token = self.poller.token
        self.assertEqual(self.poller.workers_created, 1)
        self.assertTrue(all(p.is_file() for p in schedule_os.job_paths(platform='linux')))

        revoke(update_root())
        self.assertEqual(self.poller.trigger('Timer'), 'Unscheduled')
        self.assertIsNone(self.poller.worker)
        self.assertTrue(all(not p.exists() for p in schedule_os.job_paths(platform='linux')))

        enroll(update_root(), desktop=self.desktop)
        self.assertEqual(self.poller.trigger('Login'), 'Scheduled')
        self.assertEqual(self.poller.workers_created, 2)
        self.assertIsNot(self.poller.worker, first_worker)
        self.assertNotEqual(self.poller.token, first_token)
        self.assertEqual(self.poller.worker.token, self.poller.token)

    def test_enrolled_launch_agent_checks_in_under_default_path(self):
        # An existing local install already runs the published revision. This isolates
        # the scheduled poll and reporting from the platform build toolchain.
        self.assertEqual(self.poller.trigger('timer'), 'Scheduled')
        self.assertEqual(self.installed_target(), Target(1, self.rev1))
        root = update_root()
        revoke(root)
        cli = os.environ['DOCKET_TEST_CLI']
        desktop_data = self.home / 'desktop-data'
        desktop_data.mkdir(mode=0o700)
        state = json.loads(self.hc_state.read_text())
        state['checkin'] = [cli, str(desktop_data)]
        self.hc_state.write_text(json.dumps(state))
        (self.home / '.gitconfig').write_text(
            f'[url "{self.source}"]\n\tinsteadOf = https://github.com/rpmessner/docket.git\n')

        bootstrap = Path(__file__).with_name('bootstrap')
        master, slave = pty.openpty()
        try:
            os.write(master, b'enroll\n')
            result = subprocess.run([sys.executable, bootstrap, '--enroll', '--desktop', 'desktop',
                                     '--alias', 'fixture-mac'], stdin=slave, text=True,
                                    capture_output=True, timeout=10)
        finally:
            os.close(master)
            os.close(slave)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('Pin desktop desktop (desk-42)', result.stdout)
        plist_path, = schedule_os.install(root, platform='darwin')
        python, script, *args = plistlib.loads(plist_path.read_bytes())['ProgramArguments']
        # Prove the job fetches from its configured source: start without a trusted head in the mirror.
        subprocess.run(['git', '-C', str(root / 'source.git'), 'update-ref', '-d', 'refs/heads/main'], check=True)
        subprocess.run(['git', '-C', str(root / 'source.git'), 'update-ref', '-d', 'refs/heads/integration'], check=True)
        result = subprocess.run([python, '-c', AS_LINUX, script, *args], text=True, capture_output=True,
                                env=dict(os.environ, PATH='/usr/bin:/bin:/usr/sbin:/sbin', DOCKET_UPDATER_CLI=cli),
                                timeout=20)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(json.loads((root / 'schedule-status.json').read_text())['status'], 'current')
        registry = json.loads(subprocess.check_output(
            [cli, 'updater', 'check-ins', '--json'], env=dict(os.environ, XDG_DATA_HOME=str(desktop_data))))
        self.assertEqual([(m['alias'], m['stage']) for m in registry['machines']], [('fixture-mac', 'current')])

    def enroll_mac_job(self):
        root = update_root()
        revoke(root)
        (self.home / '.gitconfig').write_text(
            f'[url "{self.source}"]\n\tinsteadOf = https://github.com/rpmessner/docket.git\n')
        desktop_data = self.home / 'desktop-data'
        desktop_data.mkdir(mode=0o700)
        state = json.loads(self.hc_state.read_text())
        state['checkin'] = [os.environ['DOCKET_TEST_CLI'], str(desktop_data)]
        self.hc_state.write_text(json.dumps(state))
        bootstrap = Path(__file__).with_name('bootstrap')
        master, slave = pty.openpty()
        try:
            os.write(master, b'enroll\n')
            result = subprocess.run([sys.executable, '-c', AS_MAC, bootstrap, '--enroll',
                                     '--desktop', 'desktop', '--alias', 'fixture-mac'],
                                    stdin=slave, text=True, capture_output=True, timeout=10)
        finally:
            os.close(master)
            os.close(slave)
        self.assertEqual(result.returncode, 0, result.stderr)
        plist_path, = schedule_os.job_paths(platform='darwin')
        return plistlib.loads(plist_path.read_bytes()), desktop_data

    def run_mac_job(self, plist, **extra_env):
        python, script, *args = plist['ProgramArguments']
        self.assertNotIn('EnvironmentVariables', plist)
        with Path(plist['StandardErrorPath']).open('w') as log:
            result = subprocess.run([python, '-c', AS_MAC, script, *args], stderr=log,
                                    env=dict(os.environ, PATH='/usr/bin:/bin:/usr/sbin:/sbin',
                                             DOCKET_UPDATER_CLI=os.environ['DOCKET_TEST_CLI'], **extra_env),
                                    timeout=20)
        self.assertEqual(result.returncode, 0, Path(plist['StandardErrorPath']).read_text())
        return json.loads((update_root() / 'schedule-status.json').read_text())

    def test_launch_agent_retries_when_hand_install_holds_the_lock(self):
        plist, desktop_data = self.enroll_mac_job()
        with install_lock(self.cli.parent):
            status = self.run_mac_job(plist)
        self.assertEqual(status['status'], 'waiting for the install lock')
        self.assertNotIn('failure_stage', status)
        self.assertNotIn('Traceback', Path(plist['StandardErrorPath']).read_text())
        self.assertNotIn('check-in', self.hc_log.read_text())
        registry = json.loads(subprocess.check_output(
            [os.environ['DOCKET_TEST_CLI'], 'updater', 'check-ins', '--json'],
            env=dict(os.environ, XDG_DATA_HOME=str(desktop_data))))
        self.assertEqual(registry['machines'], [])
        self.assertFalse((update_root() / 'pending-reports.json').exists())

    def test_launch_agent_reaches_cargo_under_default_path(self):
        cargo = self.tools / 'cargo'
        proxy = self.tools / 'rustup-proxy'
        cargo.rename(proxy)
        cargo.symlink_to(proxy.name)
        plist, _ = self.enroll_mac_job()
        # Switch the proxy target after enrollment, as a toolchain update can do.
        cargo.unlink()
        proxy.unlink()
        next_proxy = self.tools / 'next-rustup-proxy'
        next_proxy.write_text('''#!/bin/sh
set -eu
test "$PATH" = "$(dirname "$0"):/usr/bin:/bin:/usr/sbin:/sbin"
test "$1 $2 $3 $4 $5 $7" = 'install --path crates/docket-cli --locked --root --force'
test "$(git rev-parse HEAD)" = "$DOCKET_SOURCE_SHA"
printf '%s\\n' "$DOCKET_SOURCE_SHA" > "$HOME/cargo-ran"
exit 23
''')
        next_proxy.chmod(0o700)
        cargo.symlink_to(next_proxy.name)
        status = self.run_mac_job(plist)
        marker = self.home / 'cargo-ran'
        self.assertTrue(marker.exists(), status)
        self.assertEqual(marker.read_text(), self.rev1 + '\n')

    def test_failed_scheduled_build_logs_the_command_and_safe_diagnostics(self):
        plist, desktop_data = self.enroll_mac_job()
        token = grant(update_root())
        (self.tools / 'cargo').write_text(f'''#!/bin/sh
printf 'error: fixture build stopped\\n' >&2
printf 'enrollment %s and environment %s\\n' '{token}' "$CARGO_REGISTRIES_TEST_TOKEN" >&2
printf 'remote https://fixture-user:fixture-password@example.invalid/code?token=fixture-query\\n' >&2
exit 23
''')
        status = self.run_mac_job(plist, CARGO_REGISTRIES_TEST_TOKEN='fixture-env-token')
        self.assertEqual((status['status'], status['failure_stage']), ('retry', 'build'))
        registry = json.loads(subprocess.check_output(
            [os.environ['DOCKET_TEST_CLI'], 'updater', 'check-ins', '--json'],
            env=dict(os.environ, XDG_DATA_HOME=str(desktop_data))))
        machine, = registry['machines']
        self.assertEqual((machine['stage'], machine['error_code']), ('failed', 'build'))
        log = Path(plist['StandardErrorPath']).read_text()
        self.assertIn('cargo install --path crates/docket-cli --locked', log.replace("'", ''))
        self.assertIn('error: fixture build stopped', log)
        for secret in (token, 'fixture-env-token', 'fixture-password', 'fixture-query'):
            self.assertNotIn(secret, log)

    def test_legacy_mac_enrollment_without_cargo_explains_how_to_recover(self):
        plist, _ = self.enroll_mac_job()
        path = update_root() / 'enrollment.json'
        record = json.loads(path.read_text())
        del record['cargo']
        path.write_text(json.dumps(record))
        guidance = ('This enrollment predates the recorded Cargo path. '
                    'Run scripts/bootstrap --revoke and enroll again.')

        bootstrap = Path(__file__).with_name('bootstrap')
        result = subprocess.run([sys.executable, '-c', AS_MAC, bootstrap, '--check'],
                                text=True, capture_output=True, timeout=10)
        self.assertEqual((result.returncode, result.stdout), (1, guidance + '\n'))
        status = self.run_mac_job(plist)
        self.assertEqual((status['status'], status['last_error']), ('missing cargo path', guidance))
        self.assertEqual(Path(plist['StandardErrorPath']).read_text(), guidance + '\n')
        self.assertFalse(self.hc_log.exists() and 'install-receipt' in self.hc_log.read_text())

    def test_scheduled_poll_explains_missing_enrollment_prerequisites(self):
        script = Path(__file__).with_name('updater_schedule.py')
        cmd = [sys.executable, '-c', AS_LINUX, str(script), '--trigger', 'timer',
               '--cli', os.environ['DOCKET_TEST_CLI'], '--source', str(self.source), '--hc', str(self.hc)]
        cases = (
            ({}, cmd, 'missing desktop'),
            ({'desktop': self.desktop}, cmd, 'missing machine alias'),
            ({'desktop': self.desktop, 'alias': 'fixture-viewer'}, cmd[:-1] + ['/nonexistent/hc'], 'missing hc'),
            ({'desktop': self.desktop, 'alias': 'fixture-viewer'}, cmd[:-4] + cmd[-2:], 'missing updater source'),
        )
        for record, argv, expected in cases:
            with self.subTest(expected=expected):
                revoke(update_root())
                enroll(update_root(), **record)
                result = subprocess.run(argv, text=True, capture_output=True)
                self.assertEqual(result.returncode, 0, result.stderr)
                status = json.loads((update_root() / 'schedule-status.json').read_text())
                self.assertEqual(status['status'], expected)
                self.assertTrue(status.get('last_error'))
        self.assertFalse(self.hc_log.exists())

    def test_cli_entrypoint_headless_trigger_offline_and_incompatible(self):
        script = Path(__file__).with_name('updater_schedule.py')
        cmd = [sys.executable, '-c', AS_LINUX, str(script), '--trigger', 'timer',
               '--cli', os.environ['DOCKET_TEST_CLI'],
               '--source', str(self.source),
               '--hc', str(self.hc)]
        run1 = subprocess.run(cmd, text=True, capture_output=True)
        self.assertEqual(run1.returncode, 0, run1.stderr)
        self.assertEqual(self.installed_target(), Target(1, self.rev1))

        # Offline exits 0 quietly without error noise.
        self.set_desktop(state='disconnected', receipt=dict(version=1, generation=2, source_sha=self.rev2))
        run2 = subprocess.run(cmd, text=True, capture_output=True)
        self.assertEqual(run2.returncode, 0, run2.stderr)
        self.assertEqual(run2.stderr, '')
        self.assertEqual(self.installed_target(), Target(1, self.rev1))

        # Unknown receipt format exits non-zero and reports incompatible updater.
        self.set_desktop(receipt=dict(version=2, generation=2, source_sha=self.rev2))
        run3 = subprocess.run(cmd, text=True, capture_output=True)
        self.assertEqual(run3.returncode, 2)
        self.assertIn('incompatible updater', run3.stderr)
        self.assertEqual(self.installed_target(), Target(1, self.rev1))

    def test_scheduled_install_ignores_missing_and_stale_launcher_declarations(self):
        script = Path(__file__).with_name('updater_schedule.py')
        cmd = [sys.executable, '-c', AS_LINUX, str(script), '--trigger', 'timer',
               '--cli', os.environ['DOCKET_TEST_CLI'], '--source', str(self.source), '--hc', str(self.hc)]
        launcher = self.declarations / 'launcher.json'
        for generation, revision in ((1, self.rev1), (2, self.rev2)):
            with self.subTest(generation=generation):
                if generation == 2:
                    launcher.write_text('{"version":2}')
                self.set_desktop(receipt=dict(version=1, generation=generation, source_sha=revision))
                result = subprocess.run(cmd, text=True, capture_output=True, timeout=20)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(result.stderr, '')
                self.assertEqual(self.installed_target(), Target(generation, revision))

    def test_scheduled_contract_waits_for_the_guard_and_keeps_the_running_build(self):
        cli = os.environ['DOCKET_TEST_CLI']
        script = Path(__file__).with_name('updater_schedule.py')
        cmd = [sys.executable, '-c', AS_LINUX, str(script), '--trigger', 'timer',
               '--cli', cli, '--source', str(self.source), '--hc', str(self.hc)]
        desktop_data = self.home / 'desktop-data'
        desktop_data.mkdir(mode=0o700)

        def poll():
            result = subprocess.run(cmd, text=True, capture_output=True, timeout=20)
            self.assertEqual(result.returncode, 0, result.stderr)
            status = json.loads((update_root() / 'schedule-status.json').read_text())
            registry = json.loads(subprocess.check_output(
                [cli, 'updater', 'check-ins', '--json'],
                env=dict(os.environ, XDG_DATA_HOME=str(desktop_data))))
            return result.stderr, status, registry['machines'][0]

        self.assertEqual(self.poller.trigger('Timer'), 'Scheduled')
        self.git('checkout', '-q', 'integration')
        path = self.source / 'crates/docket-core/src/consumer_contract.json'
        next_version = self.contract_version + 1
        path.write_text(json.dumps(dict(json.loads(path.read_text()), version=next_version)))
        self.git('add', str(path))
        rev = self.commit_on('integration', 4)
        self.set_desktop(receipt=dict(version=1, generation=2, source_sha=rev))
        state = json.loads(self.hc_state.read_text())
        state['checkin'] = [cli, str(desktop_data)]
        self.hc_state.write_text(json.dumps(state))

        guard = self.declarations / 'guard-hook.json'
        for declaration, reported in (
                (json.dumps(dict(version=self.contract_version)), f'declares version {self.contract_version}'),
                (None, 'declares no version')):
            with self.subTest(declaration=declaration):
                if declaration is None:
                    guard.unlink()
                stderr, status, report = poll()
                self.assertIn(f'guard hook {reported}', stderr)
                self.assertIn(f'contract version {next_version}', stderr)
                self.assertEqual(status['consumer'], 'guard hook')
                self.assertEqual(report['error_code'], 'waiting_hook')
                self.assertEqual(report['running_sha'], self.rev1)
                self.assertEqual(self.installed_target(), Target(1, self.rev1))

        guard.write_text(json.dumps(dict(version=next_version)))
        stderr, status, report = poll()
        self.assertEqual(stderr, '')
        self.assertEqual((status['status'], report['stage']), ('current', 'current'))
        self.assertEqual(self.installed_target(), Target(2, rev))

    def test_relaunch_checks_the_declaration_again_after_staging(self):
        self.assertEqual(self.poller.trigger('Timer'), 'Scheduled')
        components = ConsumerComponents()
        poller = SchedulePoller(
            Path(os.environ['DOCKET_TEST_CLI']), update_root(), self.source, components, self,
            hc=str(self.hc), integration_refs=('refs/heads/integration',),
            platform='linux', os_runner=self.os_cmds.append, preflight=components,
        )
        self.window = 'Open'
        self.set_desktop(receipt=dict(version=1, generation=2, source_sha=self.rev2))
        self.assertEqual(poller.trigger('Timer'), 'Scheduled')
        self.assertEqual(poller.worker.state, 'Ready')
        (self.declarations / 'guard-hook.json').unlink()
        with redirect_stderr(io.StringIO()) as err:
            self.assertEqual(poller.relaunch(), 'Waiting')
        self.assertIn('guard hook', err.getvalue())
        self.assertEqual(self.installed_target(), Target(1, self.rev1))
        self.assertEqual(self.starts, [])

    def test_staged_status_preserves_ready_since_and_relaunch_handoff(self):
        clock = [1_700_000_000]
        self.poller.now = lambda: clock[0]
        self.assertEqual(self.poller.trigger('Timer'), 'Scheduled')
        self.assertEqual(self.installed_target(), Target(1, self.rev1))

        # Open window stages rev2 and writes ready_since + candidate into schedule-status.json.
        self.window = 'Open'
        self.set_desktop(receipt=dict(version=1, generation=2, source_sha=self.rev2))
        self.assertEqual(self.poller.trigger('Timer'), 'Scheduled')
        self.assertEqual(self.poller.worker.state, 'Ready')
        self.assertEqual(self.starts, [])
        status_path = update_root() / 'schedule-status.json'
        status1 = json.loads(status_path.read_text())
        self.assertEqual(status1['status'], 'ready')
        self.assertEqual(status1['revision'], self.rev2)
        self.assertEqual(status1['generation'], 2)
        self.assertEqual(status1['ready_since'], 1_700_000_000)
        self.assertTrue(status1['candidate'].startswith('build-'))
        builds_after_stage = len(self.builds)

        # A fresh scheduled poller 5 days later reuses the staged build and preserves ready_since.
        clock[0] += 5 * 86_400
        # A transient offline poll must not wipe the staged ready status or reset ready_since.
        self.set_desktop(state='disconnected', receipt=dict(version=1, generation=2, source_sha=self.rev2))
        offline_poller = SchedulePoller(
            Path(os.environ['DOCKET_TEST_CLI']), update_root(), self.source, self, self,
            hc=str(self.hc), integration_refs=('refs/heads/integration',),
            platform='linux', os_runner=self.os_cmds.append, now=lambda: clock[0],
        )
        self.assertEqual(offline_poller.trigger('Timer'), 'Offline')
        status_offline = json.loads(status_path.read_text())
        self.assertEqual(status_offline['status'], 'ready')
        self.assertEqual(status_offline['ready_since'], 1_700_000_000)
        self.set_desktop(state='connected', receipt=dict(version=1, generation=2, source_sha=self.rev2))

        poller2 = SchedulePoller(
            Path(os.environ['DOCKET_TEST_CLI']), update_root(), self.source, self, self,
            hc=str(self.hc), integration_refs=('refs/heads/integration',),
            platform='linux', os_runner=self.os_cmds.append, now=lambda: clock[0],
        )
        self.assertEqual(poller2.trigger('Timer'), 'Scheduled')
        self.assertEqual(len(self.builds), builds_after_stage)
        status2 = json.loads(status_path.read_text())
        self.assertEqual(status2['status'], 'ready')
        self.assertEqual(status2['ready_since'], 1_700_000_000)
        self.assertEqual(status2['candidate'], status1['candidate'])

        # A fresh relaunch handoff loads the staged candidate and activates on click.
        relauncher = SchedulePoller(
            Path(os.environ['DOCKET_TEST_CLI']), update_root(), self.source, self, self,
            hc=str(self.hc), integration_refs=('refs/heads/integration',),
            platform='linux', os_runner=self.os_cmds.append, now=lambda: clock[0],
        )
        self.assertEqual(relauncher.relaunch(), 'Current')
        self.assertEqual(len(self.starts), 1)
        self.assertEqual(self.installed_target(), Target(2, self.rev2))
        status3 = json.loads(status_path.read_text())
        self.assertEqual(status3['status'], 'current')
        self.assertNotIn('candidate', status3)
        self.assertNotIn('ready_since', status3)

    def test_failed_build_writes_failure_stage_and_relaunch_refuses(self):
        self.assertEqual(self.poller.trigger('Timer'), 'Scheduled')
        self.assertEqual(self.installed_target(), Target(1, self.rev1))
        self.window = 'Open'
        self.set_desktop(receipt=dict(version=1, generation=2, source_sha=self.rev2))
        with patch.object(self, 'stage', side_effect=RuntimeError('compile failed')):
            self.assertEqual(self.poller.trigger('Timer'), 'Scheduled')
        status = json.loads((update_root() / 'schedule-status.json').read_text())
        self.assertEqual(status['status'], 'retry')
        self.assertEqual(status['failure_stage'], 'build')
        self.assertNotIn('candidate', status)

        relauncher = SchedulePoller(
            Path(os.environ['DOCKET_TEST_CLI']), update_root(), self.source, self, self,
            hc=str(self.hc), integration_refs=('refs/heads/integration',),
            platform='linux', os_runner=self.os_cmds.append,
        )
        self.assertEqual(relauncher.relaunch(), 'Retry')
        self.assertEqual(self.starts, [])
        self.assertEqual(self.installed_target(), Target(1, self.rev1))

    def test_cli_relaunch_handoff_closes_old_window_and_verifies_new_revision(self):
        # Extend the fake built binary so `ui` records running_sha and `ui state` reports it.
        (self.tools / 'cargo').write_text('''#!/bin/sh
set -eu
test "$1 $2 $3 $4 $5 $7" = 'install --path crates/docket-cli --locked --root --force'
test "$(git rev-parse HEAD)" = "$DOCKET_SOURCE_SHA"
test "$(cat source)" != dirty
cat > "$6/bin/docket" <<EOF
#!/bin/sh
if [ "\\$1" = ui ] && [ "\\${2:-}" = install-launcher ]; then
    mkdir -p "\\$XDG_DATA_HOME/applications"
    echo "Exec=\\$HOME/.cargo/bin/docket ui" > "\\$XDG_DATA_HOME/applications/docket.desktop"
    exit
fi
if [ "\\$1" = ui ] && [ "\\${2:-}" = state ]; then
    sha="\\$(cat "\\$XDG_RUNTIME_DIR/docket/running-sha" 2>/dev/null || true)"
    [ -n "\\$sha" ] || exit 1
    printf '{"source_sha":"%s"}\\n' "\\$sha"
    exit
fi
if [ "\\$1" = ui ]; then
    mkdir -p "\\$XDG_RUNTIME_DIR/docket"
    printf '%s' "$DOCKET_SOURCE_SHA" > "\\$XDG_RUNTIME_DIR/docket/running-sha"
    exit
fi
echo '{"version":1,"window":true,"revision":"$DOCKET_SOURCE_SHA","build":"$DOCKET_UPDATE_BUILD"}'
EOF
chmod +x "$6/bin/docket"
''')
        (self.tools / 'cargo').chmod(0o755)

        script = Path(__file__).with_name('updater_schedule.py')
        base_cmd = [sys.executable, '-c', AS_LINUX, str(script),
                    '--cli', os.environ['DOCKET_TEST_CLI'],
                    '--source', str(self.source),
                    '--hc', str(self.hc)]

        # First trigger installs rev1 while window is closed.
        run1 = subprocess.run([*base_cmd, '--trigger', 'timer'], text=True, capture_output=True)
        self.assertEqual(run1.returncode, 0, run1.stderr)
        self.assertEqual(self.installed_target(), Target(1, self.rev1))

        # Start a fake open window holding the same directory lock as `docket_platform::launcher::claim`.
        lock_dir = Path(os.environ['XDG_RUNTIME_DIR']) / 'docket'
        lock_dir.mkdir(parents=True, exist_ok=True)
        holder = subprocess.Popen(
            [sys.executable, '-c',
             'import fcntl, os, signal, sys, time; '
             'fd = os.open(sys.argv[1], os.O_RDONLY | os.O_NOFOLLOW); '
             'fcntl.flock(fd, fcntl.LOCK_EX); '
             'print("ready", flush=True); '
             'signal.signal(signal.SIGTERM, lambda *_: sys.exit(0)); '
             'time.sleep(30)',
             str(lock_dir)],
            stdout=subprocess.PIPE, text=True,
        )
        def cleanup_holder():
            if holder.stdout is not None:
                holder.stdout.close()
            if holder.poll() is None:
                holder.kill()
                holder.wait()
        self.addCleanup(cleanup_holder)
        self.assertEqual(holder.stdout.readline().strip(), 'ready')

        # Second trigger stages rev2 without relaunching the open window.
        self.set_desktop(receipt=dict(version=1, generation=2, source_sha=self.rev2))
        run2 = subprocess.run([*base_cmd, '--trigger', 'timer'], text=True, capture_output=True)
        self.assertEqual(run2.returncode, 0, run2.stderr)
        self.assertIsNone(holder.poll())
        self.assertEqual(self.installed_target(), Target(1, self.rev1))
        status_ready = json.loads((update_root() / 'schedule-status.json').read_text())
        self.assertEqual(status_ready['status'], 'ready')
        self.assertEqual(status_ready['revision'], self.rev2)

        # Clicking the pill runs `--relaunch --wait-pid`: closes holder, swaps, relaunches, verifies.
        run3 = subprocess.run(
            [*base_cmd, '--relaunch', '--wait-pid', str(holder.pid)],
            text=True, capture_output=True,
        )
        self.assertEqual(run3.returncode, 0, run3.stderr)
        self.assertEqual(holder.wait(timeout=5), 0)
        self.assertEqual(self.installed_target(), Target(2, self.rev2))
        self.assertEqual((lock_dir / 'running-sha').read_text(), self.rev2)
        status_done = json.loads((update_root() / 'schedule-status.json').read_text())
        self.assertEqual(status_done['status'], 'current')
        self.assertNotIn('candidate', status_done)


class PairedRollout(Fixture):
    def setUp(self):
        super().setUp()
        from paired import Components
        self.plan = json.loads(Path(__file__).resolve().parents[1].joinpath('paired.json').read_text())
        self.repos = {}
        self.ports = {}
        self.compatible = True
        self.launcher = 'skills/dispatch/scripts/coordinator-start'
        for name, spec in self.plan['roles']['home'].items():
            repo = self.home / name
            self.repos[name] = repo
            repo.mkdir()
            subprocess.check_call(['git', 'init', '-q', repo])
            for item in spec['files'] + ['unrelated']:
                path = repo / item
                path.parent.mkdir(exist_ok=True, parents=True)
                path.write_text(item)
            self.pin(name, 'first')
        self.target = self.declare(2)
        self.up.components = Components('home', self.repos, self.lookup, self.guard, work_mac=False)

    def pin(self, name, value, launcher=None):
        repo = self.repos[name]
        if name == 'skills':
            script = repo / self.launcher
            script.write_text(launcher or '#!/bin/sh\necho pair headless isolated-lookup\necho "$1"\n')
            script.chmod(0o755)
            (repo / 'prompts/owner.md').write_text(value)
        else:
            (repo / 'docket/install').write_text(value)
        with patch.object(self, 'source', repo):
            self.git('add', '.')
            self.git('commit', '-qm', value)
            self.plan['pins'][name] = self.git('rev-parse', 'HEAD')

    def declare(self, number):
        (self.source / 'paired.json').write_text(json.dumps(self.plan))
        self.git('add', 'paired.json')
        return self.commit(number)

    def lookup(self, folder, name):
        root = folder / name
        capabilities = {'docket:install', 'prerequisites', 'live-guards'}
        if name == 'skills':
            output = subprocess.check_output([root / self.launcher, root], text=True)
            modes, location = output.splitlines()
            capabilities = set(modes.split())
            root = Path(location)
        return capabilities, {str(p.relative_to(root)): p for p in root.rglob('*') if p.is_file()}

    def guard(self, cli):
        self.assertTrue(cli.is_file())
        return self.compatible

    def test_work_requires_reviewed_merged_equivalents_and_rechecks(self):
        from paired import Components, Port
        self.up.components = Components('home', self.repos, self.lookup, self.guard,
                                        work_mac=True, port=lambda name, pin: self.ports.get((name, pin)))
        upstream = self.plan['pins'].copy()
        for name, pin in upstream.items():
            self.pin(name, 'local')
            self.ports[name, pin] = Port(self.plan['pins'][name], reviewed=True, merged=True)
        self.assertEqual(self.up.poll(), 'Current', self.up.failure)
        old = self.active.resolve()
        self.up.launched()
        self.plan['pins'] = upstream
        self.pin('skills', 'new upstream')
        self.target = self.declare(3)
        key = ('skills', self.plan['pins']['skills'])
        self.pin('skills', 'incompatible port', '#!/bin/sh\necho headless; echo "$1"\n')
        incompatible = self.plan['pins']['skills']
        self.pin('skills', 'new local')
        fork = self.plan['pins']['skills']
        for port in (None, Port(fork, False, True), Port(fork, True, False),
                     Port(key[1], True, True), Port(incompatible, True, True)):
            self.ports[key] = port
            self.assertEqual(self.up.poll(), 'Waiting', self.up.failure)
            self.assertEqual(self.up.blocker, 'Fork')
            self.assertEqual(self.active.resolve(), old)
            self.assertIsNone(self.up.candidate)
        self.ports[key] = Port(fork, True, True)
        self.assertEqual(self.up.poll(), 'Current', self.up.failure)
        self.assertEqual((self.active / 'skills/prompts/owner.md').read_text(), 'new local')
        self.assertEqual((self.active / 'dotfiles/docket/install').read_text(), 'local')

    def test_source_must_be_a_repository_root(self):
        repo = self.repos['dotfiles']
        nested = repo / 'nested'
        nested.mkdir()
        (nested / 'docket').mkdir()
        for file in ('install', 'prerequisites'):
            (nested / 'docket' / file).write_text('wrong source')
        self.pin('dotfiles', 'new')
        self.target = self.declare(3)
        self.repos['dotfiles'] = nested
        self.assertEqual(self.up.poll(), 'Retry')
        self.assertFalse(self.active.exists())

    def test_guard_rechecked_at_click(self):
        self.assertEqual(self.up.poll(), 'Current')
        old = self.active.resolve()
        self.up.launched()
        self.window = 'Open'
        self.target = self.declare(3)
        self.assertEqual(self.up.poll(), 'Ready')
        self.compatible = False
        self.assertEqual(self.up.click(), 'Waiting')
        self.assertEqual(self.up.blocker, 'Hook')
        self.assertEqual(self.active.resolve(), old)
        self.assertFalse(self.starts)
        self.compatible = True
        self.assertEqual(self.up.poll(), 'Ready')
        self.assertEqual(self.up.click(), 'Current')

    def test_old_launcher_and_stale_prompt_paths_never_activate(self):
        self.assertEqual(self.up.poll(), 'Current')
        old = self.active.resolve()
        self.up.launched()
        for index, script in enumerate(['echo headless; echo "$1"',
                                        f'echo pair headless isolated-lookup; echo "{old}/skills"'], 3):
            self.pin('skills', str(index), '#!/bin/sh\n' + script + '\n')
            self.target = self.declare(index)
            self.assertEqual(self.up.poll(), 'Retry')
            self.assertEqual(self.active.resolve(), old)
            self.assertIsNone(self.up.candidate)

    def test_viewer_needs_no_skills_and_rejects_unqualified_or_unsafe_tasks(self):
        from paired import Components
        del self.repos['skills']
        self.up.components = Components('viewer', self.repos, self.lookup, self.guard, work_mac=False)
        self.assertEqual(self.up.poll(), 'Current')
        self.assertFalse((self.active / 'skills').exists())
        old = self.active.resolve()
        pin = self.plan['pins']['dotfiles']
        self.plan['pins']['dotfiles'] = None
        self.target = self.declare(3)
        self.assertEqual(self.up.poll(), 'Retry')
        self.plan['pins']['dotfiles'] = pin
        self.plan['roles']['viewer']['dotfiles']['files'].append('unrelated')
        self.target = self.declare(4)
        self.assertEqual(self.up.poll(), 'Retry')
        self.assertEqual(self.active.resolve(), old)

    def test_pinned_set_switches_only_on_docket_change_and_rolls_back(self):
        self.assertEqual(self.up.poll(), 'Current', self.up.failure)
        old = self.active.resolve()
        self.up.launched()
        self.window = 'Open'
        self.pin('skills', 'second')
        self.pin('dotfiles', 'second')
        self.assertEqual(self.up.poll(), 'Current')
        self.assertEqual(self.active.resolve(), old)
        self.target = self.declare(3)
        self.pin('skills', 'unrelated upstream tip')
        self.assertEqual(self.up.poll(), 'Ready', self.up.failure)
        self.assertEqual(self.active.resolve(), old)
        with patch.object(self, 'running', side_effect=[ValueError('wrong build'), None]):
            self.assertEqual(self.up.click(), 'Retry')
        self.assertEqual(self.active.resolve(), old)
        for path in ('skills/prompts/owner.md', 'dotfiles/docket/install'):
            self.assertEqual((self.active / path).read_text(), 'first')
        self.assertEqual(self.up.poll(), 'Ready')
        self.assertEqual(self.up.click(), 'Current')
        for path in ('skills/prompts/owner.md', 'dotfiles/docket/install'):
            self.assertEqual((self.active / path).read_text(), 'second')
        self.assertFalse((self.active / 'skills/unrelated').exists())
        self.assertEqual(self.cli.resolve(), self.active.resolve() / 'bin/docket')


class CheckinFlow(Fixture):
    def test_bad_checkin_reply_does_not_discard_schedule_status(self):
        revoke(update_root())
        enroll(update_root(), desktop=dict(name='desktop', id='desk-1'), alias='birch-mac')
        self.git('branch', '-M', 'main')

        def send(_desktop, _report):
            raise MalformedReceipt('invalid herdr exec stdout encoding')

        poller = SchedulePoller(
            Path(os.environ['DOCKET_TEST_CLI']), update_root(), self.source, self, self,
            receipt_reader=lambda _desktop: self.target,
            platform='linux', os_runner=self.starts.append, checkin_sender=send,
        )
        with redirect_stderr(io.StringIO()) as diagnostic:
            self.assertEqual(poller.trigger('Timer'), 'Scheduled')
        status = json.loads((update_root() / 'schedule-status.json').read_text())
        self.assertEqual(status['status'], 'current')
        self.assertIn('bad desktop check-in reply: invalid herdr exec stdout encoding', diagnostic.getvalue())

    def test_checkin_before_any_activation_does_not_claim_the_candidate_as_running(self):
        revoke(update_root())
        enroll(update_root(), desktop=dict(name='desktop', id='desk-1'), alias='birch-mac')
        self.git('branch', '-M', 'main')
        received = []
        poller = SchedulePoller(
            Path(os.environ['DOCKET_TEST_CLI']), update_root(), self.source, self, self,
            receipt_reader=lambda _desktop: self.target,
            platform='linux', os_runner=self.starts.append,
            checkin_sender=lambda _desktop, report: received.append(report),
        )
        with patch.object(self, 'stage', side_effect=RuntimeError('build failed')):
            poller.trigger('timer')
        self.assertFalse(self.active.exists())
        self.assertEqual(len(received), 1)
        self.assertEqual(received[0]['target_sha'], self.target.revision)
        self.assertIsNone(received[0]['running_sha'])

    def test_delayed_failure_after_recovery_keeps_current_on_desktop(self):
        cli = Path(os.environ['DOCKET_TEST_CLI'])
        desktop_data = self.home / 'desktop-data'
        desktop_data.mkdir(mode=0o700)
        desktop = dict(name='desktop', id='desk-1')
        revoke(update_root())
        enroll(update_root(), desktop=desktop, alias='birch-mac')
        online = {'ok': False}

        def send(_desktop, report):
            if not online['ok']:
                raise DesktopUnreachable('desktop offline')
            out = subprocess.check_output(
                [str(cli), 'updater', 'check-in', '--json'],
                input=json.dumps(report),
                text=True,
                env=dict(os.environ, XDG_DATA_HOME=str(desktop_data)),
            )
            return json.loads(out)

        gen1 = self.target
        gen2 = self.commit(2)
        gen3 = self.commit(3)
        self.git('branch', '-M', 'main')
        current_target = {'t': gen1}
        poller = SchedulePoller(
            cli, update_root(), self.source, self, self,
            receipt_reader=lambda _d: current_target['t'],
            platform='linux', os_runner=lambda *a, **kw: None,
            checkin_sender=send,
        )
        # First install gen 1 while online.
        online['ok'] = True
        self.assertEqual(poller.trigger('timer'), 'Scheduled')
        self.up.launched()

        # Gen 2 fails during build while desktop check-in route is offline -> persisted locally.
        current_target['t'] = gen2
        online['ok'] = False
        with patch.object(self, 'stage', side_effect=RuntimeError('build failed')):
            self.assertEqual(poller.trigger('timer'), 'Scheduled')
        self.assertEqual(len(poller.pending_reports.load()), 1)
        self.assertEqual(poller.pending_reports.load()[0]['generation'], 2)
        self.assertEqual(poller.pending_reports.load()[0]['error_code'], 'build')

        # Reconnect and succeed on gen 3 -> sends gen 3 Current, then retries gen 2 failure.
        current_target['t'] = gen3
        online['ok'] = True
        self.assertEqual(poller.trigger('reconnect'), 'Scheduled')
        self.assertEqual(poller.pending_reports.load(), [])

        listed = json.loads(subprocess.check_output(
            [str(cli), 'updater', 'check-ins', '--json'],
            text=True,
            env=dict(os.environ, XDG_DATA_HOME=str(desktop_data)),
        ))
        self.assertEqual(len(listed['machines']), 1)
        birch = listed['machines'][0]
        self.assertEqual(birch['alias'], 'birch-mac')
        self.assertEqual(birch['status'], 'current')
        self.assertEqual(birch['generation'], 3)
        self.assertEqual(birch['running_sha'], gen3.revision)
        self.assertIn('Ignored late gen 2 build failure', birch['late_failure_note'])


if __name__ == '__main__':
    unittest.main()

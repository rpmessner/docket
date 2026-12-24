import json
import os
from pathlib import Path
import plistlib
import pty
import subprocess
import sys
import tempfile
import unittest

import enrollment
import schedule_os


class Setup(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory(prefix='viewer home ')
        self.addCleanup(scratch.cleanup)
        self.home = Path(scratch.name).resolve()
        fake_bin = self.home / 'bin'
        fake_bin.mkdir()
        self.hc = fake_bin / 'hc'
        self.hc.write_text('#!/bin/sh\n'
                           'test "$*" = "machine ls --json" || exit 2\n'
                           'printf \'{"machines":[{"name":"other","id":"other-1"},'
                           '{"name":"desktop","id":"desk-77","state":"connected"}]}\\n\'\n')
        self.hc.chmod(0o700)
        self.cargo = fake_bin / 'cargo'
        self.cargo.write_text('#!/bin/sh\necho cargo 1.0\n')
        self.cargo.chmod(0o700)

    def setup_command(self, action, answer=None, *, extra_args=(), extra_env=None, as_mac=False):
        master, slave = pty.openpty()
        try:
            if answer is not None:
                os.write(master, (answer + '\n').encode())
            env = dict(os.environ, HOME=str(self.home),
                       XDG_DATA_HOME=str(self.home / 'data'),
                       XDG_CONFIG_HOME=str(self.home / 'config'),
                       PATH=f'{self.hc.parent}:{os.environ["PATH"]}')
            if action == '--enroll' and not extra_args:
                extra_args = ('--desktop', 'desktop', '--alias', 'viewer-7')
            if extra_env:
                env.update(extra_env)
            bootstrap = Path(__file__).with_name('bootstrap')
            cmd = [bootstrap]
            if as_mac:
                code = ("import os, runpy, sys; sys.platform = 'darwin'; sys.argv = sys.argv[1:]; "
                        "sys.path.insert(0, os.path.dirname(sys.argv[0])); "
                        "runpy.run_path(sys.argv[0], run_name='__main__')")
                cmd = [sys.executable, '-c', code, bootstrap]
            return subprocess.run([*cmd, action, *extra_args],
                                  stdin=slave if answer is not None else subprocess.DEVNULL,
                                  env=env,
                                  text=True, capture_output=True, timeout=5)
        finally:
            os.close(master)
            os.close(slave)

    def test_local_grant_is_once_and_revocable(self):
        self.prepare_remote()
        enrolled = self.setup_command('--enroll', 'enroll')
        self.assertEqual(enrolled.returncode, 0, enrolled.stderr)
        for phrase in ('owner', 'github.com/rpmessner/docket', 'runs new code', 'click',
                       'Report only', 'fork edits', '--revoke'):
            self.assertIn(phrase, enrolled.stdout)
        record, = self.home.rglob('enrollment.json')
        self.assertEqual(record.stat().st_mode & 0o777, 0o600)
        original = record.read_bytes()
        self.assertEqual(self.setup_command('--enroll').returncode, 0)
        self.assertEqual(record.read_bytes(), original)
        self.assertEqual(self.setup_command('--check').returncode, 0)
        self.assertEqual(self.setup_command('--revoke').returncode, 0)
        self.assertFalse(record.exists())
        self.assertNotEqual(self.setup_command('--check').returncode, 0)
        self.assertEqual(self.setup_command('--enroll', 'enroll').returncode, 0)
        self.assertNotEqual(record.read_bytes(), original)

    def test_pairing_and_past_install_are_not_consent(self):
        for name in ('.cargo/bin/docket', '.config/herdr-core/config.toml'):
            path = self.home / name
            path.parent.mkdir(parents=True)
            path.write_text('existing')
        for result in (self.setup_command('--check'), self.setup_command('--enroll'),
                       self.setup_command('--enroll', 'no')):
            self.assertIn('Automatic updates not enabled', result.stdout)
            self.assertNotEqual(result.returncode, 0)
        self.assertEqual((self.home / '.cargo/bin/docket').read_text(), 'existing')
        self.assertFalse(list(self.home.rglob('*.json')))

    def test_enroll_pins_desktop_installs_os_job_and_revoke_withdraws_it(self):
        self.prepare_remote()
        enrolled = self.setup_command('--enroll', 'enroll',
                                      extra_args=('--desktop', 'desktop', '--desktop-id', 'desk-77',
                                                  '--alias', 'viewer-7'))
        self.assertEqual(enrolled.returncode, 0, enrolled.stderr)
        self.assertIn('Pin desktop desktop (desk-77)', enrolled.stdout)
        record, = self.home.rglob('enrollment.json')
        data = json.loads(record.read_text())
        self.assertEqual(data['desktop'], dict(name='desktop', id='desk-77'))
        self.assertEqual(data['source'], enrollment.SOURCE)
        old_home = os.environ.get('HOME')
        old_cfg = os.environ.get('XDG_CONFIG_HOME')
        os.environ['HOME'] = str(self.home)
        os.environ['XDG_CONFIG_HOME'] = str(self.home / 'config')
        try:
            paths = schedule_os.job_paths()
            self.assertTrue(all(p.is_file() for p in paths))
            self.assertEqual(self.setup_command('--revoke').returncode, 0)
            self.assertTrue(all(not p.exists() for p in paths))
        finally:
            if old_home is None:
                os.environ.pop('HOME', None)
            else:
                os.environ['HOME'] = old_home
            if old_cfg is None:
                os.environ.pop('XDG_CONFIG_HOME', None)
            else:
                os.environ['XDG_CONFIG_HOME'] = old_cfg

    def test_enroll_confirms_directory_identity_and_owner_alias(self):
        self.prepare_remote()
        enrolled = self.setup_command('--enroll', 'viewer-7\nenroll', extra_args=('--desktop', 'desktop'))
        self.assertEqual(enrolled.returncode, 0, enrolled.stderr)
        record, = self.home.rglob('enrollment.json')
        data = json.loads(record.read_text())
        self.assertIn('Pin desktop desktop (desk-77)', enrolled.stdout)
        self.assertIn('viewer-7', enrolled.stdout)
        self.assertEqual(data['desktop'], dict(name='desktop', id='desk-77'))
        self.assertEqual(data['alias'], 'viewer-7')

    def test_enroll_never_guesses_the_desktop_or_accepts_an_invalid_alias(self):
        for args, error in (
            (('--alias', 'viewer-7'), 'choose --desktop'),
            (('--desktop', 'desktop', '--alias', '.bad'), 'choose --alias'),
            (('--desktop', 'desktop', '--alias', 'viewer-7', '--desktop-id', 'wrong'),
             'does not match the expected Herdr ID'),
        ):
            with self.subTest(args=args):
                result = self.setup_command('--enroll', 'enroll', extra_args=args)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn(error, result.stderr)
        self.assertFalse(list(self.home.rglob('enrollment.json')))

    def test_enroll_refuses_the_desktop_name_as_this_machine_alias(self):
        self.prepare_remote()
        expected = 'The alias names this machine, not the pinned desktop. Choose a different alias.'
        for args, answer in (
            (('--desktop', 'desktop', '--alias', 'desktop'), 'enroll'),
            (('--desktop', 'desktop'), 'desktop\nenroll'),
            (('--desktop', 'desktop', '--alias', 'Desktop'), 'enroll'),
        ):
            with self.subTest(args=args):
                result = self.setup_command('--enroll', answer, extra_args=args)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn(expected, result.stderr)
                if '--alias' not in args:
                    self.assertIn('Name for this machine (not the pinned desktop): ', result.stdout)
        self.assertFalse(list(self.home.rglob('enrollment.json')))

    def test_check_tells_legacy_matching_alias_to_revoke_and_reenroll(self):
        self.prepare_remote()
        enrolled = self.setup_command('--enroll', 'enroll')
        self.assertEqual(enrolled.returncode, 0, enrolled.stderr)
        record, = self.home.rglob('enrollment.json')
        data = json.loads(record.read_text())
        data['alias'] = data['desktop']['name']
        record.write_text(json.dumps(data))
        original = record.read_bytes()

        result = self.setup_command('--check')
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(result.stdout, 'The alias matches the pinned desktop. Run scripts/bootstrap --revoke '
                                       'and enroll again with this machine’s own name.\n')
        self.assertEqual(record.read_bytes(), original)

    def test_mac_enrollment_refuses_when_cargo_is_missing(self):
        self.prepare_remote()
        self.cargo.unlink()
        result = self.setup_command('--enroll', 'enroll', as_mac=True,
                                    extra_env={'PATH': str(self.hc.parent)})
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(result.stderr, 'Cannot enroll: cargo not found on PATH. '
                                        'Install Rust or fix PATH and retry.\n')
        self.assertFalse(list(self.home.rglob('enrollment.json')))

    def asdf_toolchain(self):
        """Shims that need `asdf`, which only the owner's PATH has, in front of a real toolchain."""
        asdf = self.home / 'asdf-bin'
        real = self.home / 'toolchain/bin'
        shims = self.home / 'shims'
        for folder in (asdf, real, shims):
            folder.mkdir(parents=True)
        (asdf / 'asdf').write_text('#!/bin/sh\nexit 0\n')
        (real / 'cargo').write_text('#!/bin/sh\necho cargo 1.0\n')
        (real / 'rustc').write_text('#!/bin/sh\n'
                                    'test "$*" = "--print sysroot" && echo "$(dirname "$0")/.." && exit 0\n'
                                    'echo rustc 1.0\n')
        for name in ('cargo', 'rustc'):
            (shims / name).write_text('#!/bin/sh\n'
                                      'asdf >/dev/null || exit 127\n'
                                      f'exec "{real / name}" "$@"\n')
        for path in (*asdf.iterdir(), *real.iterdir(), *shims.iterdir()):
            path.chmod(0o700)
        return asdf, real, shims

    def test_mac_enrollment_records_the_real_toolchain_behind_version_manager_shims(self):
        self.prepare_remote()
        asdf, real, shims = self.asdf_toolchain()
        self.cargo.unlink()
        result = self.setup_command('--enroll', 'enroll', as_mac=True, extra_env={
            'PATH': f'{shims}:{asdf}:{self.hc.parent}:{os.environ["PATH"]}'})
        self.assertEqual(result.returncode, 0, result.stderr)
        record, = self.home.rglob('enrollment.json')
        self.assertEqual(Path(json.loads(record.read_text())['cargo']).resolve(), (real / 'cargo').resolve())

    def test_mac_enrollment_refuses_a_cargo_that_fails_under_launchd_path(self):
        self.prepare_remote()
        asdf, real, shims = self.asdf_toolchain()
        self.cargo.unlink()
        (real / 'rustc').write_text('#!/bin/sh\nexit 3\n')  # No sysroot to resolve, and it fails.
        result = self.setup_command('--enroll', 'enroll', as_mac=True, extra_env={
            'PATH': f'{shims}:{asdf}:{self.hc.parent}:{os.environ["PATH"]}'})
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('Cannot enroll: cargo does not run under the scheduler\'s PATH', result.stderr)
        self.assertFalse(list(self.home.rglob('enrollment.json')))

    def test_build_path_puts_the_recorded_toolchain_first(self):
        self.assertEqual(enrollment.toolchain_path('/t/bin/cargo', '/usr/bin:/bin'), '/t/bin:/usr/bin:/bin')
        self.assertEqual(enrollment.toolchain_path('cargo', '/usr/bin'), '/usr/bin')

    def test_alias_equal_to_the_desktop_name_in_any_case_is_refused(self):
        with self.assertRaises(ValueError):
            enrollment.require_distinct_alias('Desktop', dict(name='desktop', id='d'))

    def prepare_remote(self):
        remote = self.home / 'fixture-remote'
        subprocess.run(['git', 'init', '-q', '-b', 'main', str(remote)], check=True)
        subprocess.run(['git', '-C', str(remote), '-c', 'user.name=Fixture',
                        '-c', 'user.email=fixture@example.invalid', 'commit', '-qm', 'Published',
                        '--allow-empty'], check=True)
        (self.home / '.gitconfig').write_text(
            f'[url "{remote}"]\n\tinsteadOf = https://github.com/rpmessner/docket.git\n')
        return remote

    def test_enroll_prepares_private_source_from_canonical_remote(self):
        remote = self.prepare_remote()
        enrolled = self.setup_command('--enroll', 'enroll')
        self.assertEqual(enrolled.returncode, 0, enrolled.stderr)
        self.assertIn('https://github.com/rpmessner/docket.git', enrolled.stdout)
        record, = self.home.rglob('enrollment.json')
        source = record.parent / 'source.git'
        data = json.loads(record.read_text())
        self.assertEqual(data['build_source'], {'path': str(source), 'remote': 'origin'})
        self.assertEqual(subprocess.check_output(['git', '-C', str(source), 'rev-parse', 'refs/heads/main']),
                         subprocess.check_output(['git', '-C', str(remote), 'rev-parse', 'HEAD']))

    def test_os_schedule_linux_and_mac_units_and_withdrawal(self):
        self.prepare_remote()
        old_home = os.environ.get('HOME')
        old_cfg = os.environ.get('XDG_CONFIG_HOME')
        os.environ['HOME'] = str(self.home)
        os.environ['XDG_CONFIG_HOME'] = str(self.home / 'config')
        try:
            root = enrollment.update_root()
            with self.assertRaises(ValueError):
                schedule_os.install(root, platform='linux')
            with self.assertRaises(ValueError):
                schedule_os.install(root, platform='darwin')

            enrollment.enroll(root, desktop=dict(name='desktop', id='desk-1'), alias='viewer-7',
                              hc=self.hc, provision_source=True)

            linux_cmds = []
            written = schedule_os.install(root, platform='linux', runner=linux_cmds.append)
            self.assertEqual(len(written), 4)
            self.assertTrue(all(p.is_file() for p in written))
            timer_text = (self.home / 'config/systemd/user/docket-updater.timer').read_text()
            self.assertIn('OnUnitActiveSec=300s', timer_text)
            for unit in written:
                if unit.suffix == '.service':
                    self.assertIn(f'--hc "{self.hc}" --source "{root / "source.git"}" --fetch-remote origin',
                                  unit.read_text())
            self.assertIn(['systemctl', '--user', 'daemon-reload'], linux_cmds)
            self.assertIn(['systemctl', '--user', 'enable', '--now', *schedule_os.LINUX_ENABLED], linux_cmds)
            # Idempotent reinstall does not bounce systemd.
            linux_cmds.clear()
            schedule_os.install(root, platform='linux', runner=linux_cmds.append)
            self.assertEqual(linux_cmds, [])
            # Unmanaged unit file is untouched by withdrawal.
            unmanaged = self.home / 'config/systemd/user/other.service'
            unmanaged.write_text('[Unit]\nDescription=Other\n')
            removed = schedule_os.withdraw(platform='linux', runner=linux_cmds.append)
            self.assertEqual(len(removed), 4)
            self.assertTrue(all(not p.exists() for p in written))
            self.assertTrue(unmanaged.exists())
            self.assertIn(['systemctl', '--user', 'disable', '--now', *schedule_os.LINUX_ENABLED], linux_cmds)

            mac_cmds = []
            mac_written = schedule_os.install(root, platform='darwin', runner=mac_cmds.append)
            self.assertEqual(len(mac_written), 1)
            self.assertEqual(mac_written[0].name, 'org.docketapp.docket-updater.plist')
            plist = plistlib.loads(mac_written[0].read_bytes())
            self.assertEqual(plist['Label'], 'org.docketapp.docket-updater')
            self.assertEqual(plist['ProgramArguments'][2:],
                             ['--trigger', 'timer', '--hc', str(self.hc),
                              '--source', str(root / 'source.git'), '--fetch-remote', 'origin'])
            self.assertEqual(subprocess.check_output(
                [plist['ProgramArguments'][5], 'machine', 'ls', '--json'], text=True,
                env={'HOME': str(self.home), 'PATH': '/usr/bin:/bin:/usr/sbin:/sbin'}),
                '{"machines":[{"name":"other","id":"other-1"},'
                '{"name":"desktop","id":"desk-77","state":"connected"}]}\n')
            self.assertTrue(plist['RunAtLoad'])
            self.assertEqual(plist['StartInterval'], 300)
            self.assertEqual(plist['WatchPaths'], ['/Library/Preferences/SystemConfiguration'])
            self.assertEqual(plist['LimitLoadToSessionType'], 'Aqua')
            self.assertEqual(plist['ProcessType'], 'Background')
            self.assertEqual(len(mac_cmds), 2)
            self.assertEqual(mac_cmds[0][:2], ['launchctl', 'bootout'])
            self.assertEqual(mac_cmds[1][:2], ['launchctl', 'bootstrap'])
            # Idempotent reinstall does not bootout a running LaunchAgent.
            mac_cmds.clear()
            schedule_os.install(root, platform='darwin', runner=mac_cmds.append)
            self.assertEqual(mac_cmds, [])
            mac_removed = schedule_os.withdraw(platform='darwin', runner=mac_cmds.append)
            self.assertEqual(mac_removed, mac_written)
            self.assertFalse(mac_written[0].exists())
            self.assertEqual(mac_cmds[0][:2], ['launchctl', 'bootout'])
        finally:
            if old_home is None:
                os.environ.pop('HOME', None)
            else:
                os.environ['HOME'] = old_home
            if old_cfg is None:
                os.environ.pop('XDG_CONFIG_HOME', None)
            else:
                os.environ['XDG_CONFIG_HOME'] = old_cfg

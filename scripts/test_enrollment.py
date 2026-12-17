import json
import os
from pathlib import Path
import plistlib
import pty
import subprocess
import tempfile
import unittest

import enrollment
import schedule_os


class Setup(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory(prefix='viewer home ')
        self.addCleanup(scratch.cleanup)
        self.home = Path(scratch.name).resolve()

    def setup_command(self, action, answer=None, *, extra_args=(), extra_env=None):
        master, slave = pty.openpty()
        try:
            if answer is not None:
                os.write(master, (answer + '\n').encode())
            env = dict(os.environ, HOME=str(self.home),
                       XDG_DATA_HOME=str(self.home / 'data'),
                       XDG_CONFIG_HOME=str(self.home / 'config'))
            if extra_env:
                env.update(extra_env)
            return subprocess.run([Path(__file__).with_name('bootstrap'), action, *extra_args],
                                  stdin=slave if answer is not None else subprocess.DEVNULL,
                                  env=env,
                                  text=True, capture_output=True, timeout=5)
        finally:
            os.close(master)
            os.close(slave)

    def test_local_grant_is_once_and_revocable(self):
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
        enrolled = self.setup_command('--enroll', 'enroll',
                                      extra_args=('--desktop', 'desktop', '--desktop-id', 'desk-1'))
        self.assertEqual(enrolled.returncode, 0, enrolled.stderr)
        self.assertIn('Pin desktop desktop (desk-1)', enrolled.stdout)
        record, = self.home.rglob('enrollment.json')
        data = json.loads(record.read_text())
        self.assertEqual(data['desktop'], dict(name='desktop', id='desk-1'))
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

    def test_enroll_resolves_desktop_id_via_hc(self):
        fake_bin = self.home / 'bin'
        fake_bin.mkdir()
        hc = fake_bin / 'hc'
        hc.write_text('#!/bin/sh\n'
                      'printf \'{"machines":[{"name":"desktop","id":"desk-77","state":"connected"}]}\\n\'\n')
        hc.chmod(0o700)
        enrolled = self.setup_command(
            '--enroll', 'enroll',
            extra_args=('--desktop', 'desktop'),
            extra_env={'PATH': f"{fake_bin}:{os.environ.get('PATH', '')}"},
        )
        self.assertEqual(enrolled.returncode, 0, enrolled.stderr)
        record, = self.home.rglob('enrollment.json')
        self.assertEqual(json.loads(record.read_text())['desktop'], dict(name='desktop', id='desk-77'))

    def test_os_schedule_linux_and_mac_units_and_withdrawal(self):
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

            enrollment.enroll(root, desktop=dict(name='desktop', id='desk-1'))

            linux_cmds = []
            written = schedule_os.install(root, platform='linux', runner=linux_cmds.append)
            self.assertEqual(len(written), 4)
            self.assertTrue(all(p.is_file() for p in written))
            timer_text = (self.home / 'config/systemd/user/docket-updater.timer').read_text()
            self.assertIn('OnUnitActiveSec=300s', timer_text)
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

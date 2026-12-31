import os
from pathlib import Path
import plistlib
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

import enrollment
import schedule_os


class Setup(unittest.TestCase):
    def setUp(self):
        home = self.enterContext(tempfile.TemporaryDirectory(prefix='viewer home '))
        self.home = Path(home).resolve()
        self.enterContext(patch.dict(os.environ, HOME=str(self.home),
                                     XDG_CONFIG_HOME=str(self.home / 'config')))
        self.root = enrollment.update_root()

    def bootstrap(self, *args):
        script = Path(__file__).with_name('bootstrap')
        return subprocess.run([sys.executable, '-B', script, *args], text=True,
                              capture_output=True, timeout=5)

    def test_bootstrap_no_longer_accepts_enrollment(self):
        result = self.bootstrap('--enroll', '--desktop', 'desktop', '--alias', 'viewer-7')
        self.assertEqual(result.returncode, 2)
        self.assertIn('usage:', result.stderr)
        self.assertNotIn('--enroll', self.bootstrap('--help').stdout)
        self.assertFalse(self.root.exists())

    def test_bootstrap_revokes_the_old_grant_and_job(self):
        cargo = Path('/fixture/bin/cargo')
        enrollment.enroll(self.root, desktop={'name': 'desktop', 'id': 'desk-1'}, alias='viewer-7',
                          hc=Path('/fixture/bin/hc'), cargo=cargo)
        record = self.root / 'enrollment.json'
        data = enrollment.read(record)
        data['build_source'] = enrollment.build_source(self.root)
        enrollment.write(record, data)
        paths = schedule_os.install(self.root)
        status = self.root / 'schedule-status.json'
        status.write_text('{"version":1,"status":"retry"}')
        self.assertEqual(self.bootstrap('--check').stdout, 'Enrolled for automatic updates\n')
        self.assertEqual(self.bootstrap('--revoke').returncode, 0)
        self.assertFalse(record.exists())
        self.assertFalse(status.exists())
        self.assertTrue(all(not path.exists() for path in paths))
        self.assertEqual(self.bootstrap('--check').stdout, 'Automatic updates not enabled\n')

    def test_build_path_puts_the_recorded_toolchain_first(self):
        self.assertEqual(enrollment.toolchain_path('/t/bin/cargo', '/usr/bin:/bin'), '/t/bin:/usr/bin:/bin')
        self.assertEqual(enrollment.toolchain_path('cargo', '/usr/bin'), '/usr/bin')

    def test_os_schedule_linux_and_mac_units_and_withdrawal(self):
        for platform in ('linux', 'darwin'):
            with self.assertRaises(ValueError):
                schedule_os.install(self.root, platform=platform)

        hc = self.home / 'bin/hc'
        enrollment.enroll(self.root, desktop={'name': 'desktop', 'id': 'desk-1'}, alias='viewer-7', hc=hc)
        record = self.root / 'enrollment.json'
        data = enrollment.read(record)
        data['build_source'] = enrollment.build_source(self.root)
        enrollment.write(record, data)

        linux_cmds = []
        written = schedule_os.install(self.root, platform='linux', runner=linux_cmds.append)
        self.assertEqual(len(written), 4)
        self.assertTrue(all(p.is_file() for p in written))
        timer_text = (self.home / 'config/systemd/user/docket-updater.timer').read_text()
        self.assertIn('OnUnitActiveSec=300s', timer_text)
        for unit in written:
            if unit.suffix == '.service':
                self.assertIn(f'--hc "{hc}" --source "{self.root / "source.git"}" --fetch-remote origin',
                              unit.read_text())
        self.assertIn(['systemctl', '--user', 'daemon-reload'], linux_cmds)
        self.assertIn(['systemctl', '--user', 'enable', '--now', *schedule_os.LINUX_ENABLED], linux_cmds)
        linux_cmds.clear()
        schedule_os.install(self.root, platform='linux', runner=linux_cmds.append)
        self.assertEqual(linux_cmds, [])
        unmanaged = self.home / 'config/systemd/user/other.service'
        unmanaged.write_text('[Unit]\nDescription=Other\n')
        removed = schedule_os.withdraw(platform='linux', runner=linux_cmds.append, check=True)
        self.assertEqual(len(removed), 4)
        self.assertTrue(all(not p.exists() for p in written))
        self.assertTrue(unmanaged.exists())
        self.assertIn(['systemctl', '--user', 'disable', '--now', *schedule_os.LINUX_ENABLED], linux_cmds)
        self.assertIn(['systemctl', '--user', 'stop', 'docket-updater.service'], linux_cmds)

        mac_cmds = []
        mac_written = schedule_os.install(self.root, platform='darwin', runner=mac_cmds.append)
        self.assertEqual(len(mac_written), 1)
        self.assertEqual(mac_written[0].name, 'org.docketapp.docket-updater.plist')
        plist = plistlib.loads(mac_written[0].read_bytes())
        self.assertEqual(plist['Label'], 'org.docketapp.docket-updater')
        self.assertEqual(plist['ProgramArguments'][2:],
                         ['--trigger', 'timer', '--hc', str(hc),
                          '--source', str(self.root / 'source.git'), '--fetch-remote', 'origin'])
        self.assertTrue(plist['RunAtLoad'])
        self.assertEqual(plist['StartInterval'], 300)
        self.assertEqual(plist['WatchPaths'], ['/Library/Preferences/SystemConfiguration'])
        self.assertEqual(plist['LimitLoadToSessionType'], 'Aqua')
        self.assertEqual(plist['ProcessType'], 'Background')
        self.assertEqual(len(mac_cmds), 2)
        self.assertEqual(mac_cmds[0][:2], ['launchctl', 'bootout'])
        self.assertEqual(mac_cmds[1][:2], ['launchctl', 'bootstrap'])
        mac_cmds.clear()
        schedule_os.install(self.root, platform='darwin', runner=mac_cmds.append)
        self.assertEqual(mac_cmds, [])
        mac_removed = schedule_os.withdraw(platform='darwin', runner=mac_cmds.append)
        self.assertEqual(mac_removed, mac_written)
        self.assertFalse(mac_written[0].exists())
        self.assertEqual(mac_cmds[0][:2], ['launchctl', 'bootout'])

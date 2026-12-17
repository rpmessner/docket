import os
from pathlib import Path
import pty
import subprocess
import tempfile
import unittest


class Setup(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory(prefix='viewer home ')
        self.addCleanup(scratch.cleanup)
        self.home = Path(scratch.name).resolve()

    def setup_command(self, action, answer=None):
        master, slave = pty.openpty()
        try:
            if answer is not None:
                os.write(master, (answer + '\n').encode())
            return subprocess.run([Path(__file__).with_name('bootstrap'), action],
                                  stdin=slave if answer is not None else subprocess.DEVNULL,
                                  env=dict(os.environ, HOME=str(self.home), XDG_DATA_HOME=str(self.home / 'data')),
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

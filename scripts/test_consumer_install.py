import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

from consumer_contract import declaration_version
from mac.install import install


class ConsumerInstallTests(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.home = Path(scratch.name)
        self.cargo_root = self.home / '.cargo'
        self.cli = self.cargo_root / 'bin/docket'
        self.cli.parent.mkdir(parents=True)
        self.cli.write_text('old docket')
        self.app = self.home / 'Applications/Docket.app'
        declarations = self.home / '.config/docket/consumer-contract'
        declarations.mkdir(parents=True)
        (declarations / 'guard-hook.json').write_text('{"version":3}')
        self.tools = self.home / 'tools'
        self.tools.mkdir()
        cargo = self.tools / 'cargo'
        cargo.write_text('#!/bin/sh\nprintf "%s" "new docket" > "$HOME/.cargo/bin/docket"\n')
        cargo.chmod(0o755)
        env = patch.dict(os.environ, HOME=str(self.home), PATH=f'{self.tools}:{os.environ["PATH"]}')
        env.start()
        self.addCleanup(env.stop)

    def linux_install(self, *args):
        script = Path(__file__).with_name('install.py')
        return subprocess.run([sys.executable, script, *args], text=True, capture_output=True)

    def test_manual_install_stops_before_writing_when_a_consumer_is_missing(self):
        result = self.linux_install()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('dispatch launcher declares no version', result.stderr)
        self.assertIn('JSON refusal codes', result.stderr)
        self.assertIn('contract version 3', result.stderr)
        self.assertIn('launcher.json', result.stderr)
        self.assertEqual(self.cli.read_text(), 'old docket')

    def test_only_a_named_override_allows_the_install_to_proceed(self):
        wrong = self.linux_install('--accept-behind', 'guard-hook')
        self.assertNotEqual(wrong.returncode, 0)
        self.assertEqual(self.cli.read_text(), 'old docket')
        result = self.linux_install('--accept-behind', 'launcher')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('dispatch launcher', result.stderr)
        self.assertEqual(self.cli.read_text(), 'new docket')

    def test_invalid_declarations_do_not_authorize_an_install(self):
        declaration = self.home / '.config/docket/consumer-contract/launcher.json'
        for invalid in (
            '[1]', '{"version":true}', '{"version":1,"version":1}', '{"version":0}',
            '{"version":1,"issue_chat":"true","executable":"/bin/coordinator-start"}',
            '{"version":1,"issue_chat":true,"executable":["/bin/coordinator-start"]}',
            '{"version":1,"issue_chat":false,"issue_chat":true,"executable":"/bin/coordinator-start"}',
            '{"version":1,"issue_chat":true,"executable":"/bin/coordinator-start","unknown":1}',
            '{"version":1,"executable":"' + 'x' * 8192 + '"}',
        ):
            with self.subTest(invalid=invalid):
                declaration.write_text(invalid)
                result = self.linux_install()
                self.assertNotEqual(result.returncode, 0)
                self.assertIn('dispatch launcher declares no version', result.stderr)
                self.assertEqual(self.cli.read_text(), 'old docket')

    def test_matching_declarations_allow_a_quiet_install(self):
        (self.home / '.config/docket/consumer-contract/launcher.json').write_text('{"version":3}')
        result = self.linux_install()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stderr, '')
        self.assertEqual(self.cli.read_text(), 'new docket')

    def test_full_launcher_declaration_allows_a_quiet_install(self):
        declaration = self.home / '.config/docket/consumer-contract/launcher.json'
        executable = '/opt/' + 'directory/' * 30 + 'coordinator-start'
        declaration.write_text(f'{{"version":3,"issue_chat":true,"executable":"{executable}"}}')
        self.assertEqual(declaration_version(declaration), 3)
        result = self.linux_install()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stderr, '')
        self.assertEqual(self.cli.read_text(), 'new docket')

    def test_launcher_fields_do_not_authorize_the_guard(self):
        declaration = self.home / '.config/docket/consumer-contract/guard-hook.json'
        declaration.write_text('{"version":1,"issue_chat":true,"executable":"/bin/coordinator-start"}')
        self.assertIsNone(declaration_version(declaration))

    def test_mac_install_does_not_touch_either_destination_if_the_launcher_is_behind(self):
        def run(*args):
            if args[:2] == ('git', 'status'):
                return ''
            if args[:2] == ('git', 'rev-parse'):
                return 'fake-revision'
            self.fail(f'install must stop before running {args}')

        with self.assertRaisesRegex(ValueError, 'dispatch launcher.*JSON refusal codes'):
            install(self.app, self.cargo_root, run)
        self.assertEqual(self.cli.read_text(), 'old docket')
        self.assertFalse(self.app.exists())

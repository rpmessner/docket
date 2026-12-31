import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

from consumer_contract import CONTRACT, ROOT, declaration_version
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
        self.guard = declarations / 'guard-hook.json'
        self.contract_version = json.loads((ROOT / CONTRACT).read_text())['version']
        self.guard.write_text(json.dumps({'version': self.contract_version}))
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

    def test_manual_install_stops_before_writing_when_the_guard_is_missing(self):
        self.guard.unlink()
        result = self.linux_install()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('guard hook declares no version', result.stderr)
        self.assertIn('JSON refusal codes', result.stderr)
        self.assertIn(f'contract version {self.contract_version}.', result.stderr)
        self.assertIn('guard-hook.json', result.stderr)
        self.assertEqual(self.cli.read_text(), 'old docket')

    def test_only_a_guard_hook_override_allows_the_install_to_proceed(self):
        self.guard.write_text('{"version":3}')
        wrong = self.linux_install('--accept-behind', 'launcher')
        self.assertNotEqual(wrong.returncode, 0)
        self.assertIn('unknown consumer: launcher; choose guard-hook', wrong.stderr)
        self.assertEqual(self.cli.read_text(), 'old docket')
        result = self.linux_install('--accept-behind', 'guard-hook')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('guard hook declares version 3', result.stderr)
        self.assertEqual(self.cli.read_text(), 'new docket')

    def test_invalid_guard_declarations_do_not_authorize_an_install(self):
        version = self.contract_version
        for invalid in (
            '[1]', '{"version":true}', f'{{"version":{version},"version":{version}}}', '{"version":0}',
            f'{{"version":{version},"issue_chat":true,"executable":"/bin/coordinator-start"}}',
            f'{{"version":{version}}}' + ' ' * 256,
        ):
            with self.subTest(invalid=invalid):
                self.guard.write_text(invalid)
                result = self.linux_install()
                self.assertNotEqual(result.returncode, 0)
                self.assertIn('guard hook declares no version', result.stderr)
                self.assertEqual(self.cli.read_text(), 'old docket')

    def test_current_guard_allows_install_with_or_without_a_launcher_declaration(self):
        declaration = self.home / '.config/docket/consumer-contract/launcher.json'
        for launcher in (None, '{"version":2,"issue_chat":true,"executable":"/bin/coordinator-start"}'):
            with self.subTest(launcher=launcher):
                self.cli.write_text('old docket')
                if launcher is not None:
                    declaration.write_text(launcher)
                result = self.linux_install()
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(result.stderr, '')
                self.assertEqual(self.cli.read_text(), 'new docket')

    def test_launcher_fields_do_not_authorize_the_guard(self):
        declaration = self.home / '.config/docket/consumer-contract/guard-hook.json'
        declaration.write_text('{"version":1,"issue_chat":true,"executable":"/bin/coordinator-start"}')
        self.assertIsNone(declaration_version(declaration))

    def test_mac_install_does_not_touch_either_destination_if_the_guard_is_behind(self):
        self.guard.write_text('{"version":3}')

        def run(*args):
            if args[:2] == ('git', 'status'):
                return ''
            if args[:2] == ('git', 'rev-parse'):
                return 'fake-revision'
            self.fail(f'install must stop before running {args}')

        with self.assertRaisesRegex(ValueError, 'guard hook.*JSON refusal codes'):
            install(self.app, self.cargo_root, run)
        self.assertEqual(self.cli.read_text(), 'old docket')
        self.assertFalse(self.app.exists())

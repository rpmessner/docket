from contextlib import redirect_stderr
import io
import json
import os
from pathlib import Path
import plistlib
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

from consumer_contract import CONTRACT, ROOT, declaration_version
from enrollment import enroll
from install import main as linux_install_main
from mac.install import install


class ConsumerInstallTests(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.home = Path(scratch.name).resolve()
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
        cargo.write_text('#!/bin/sh\nset -eu\ncli="$HOME/.cargo/bin/docket"\n'
                         'if [ -L "$cli" ]; then\n'
                         '  test "$5" = --root && test "$6" = "$HOME/.cargo" && test "$7" = --force || exit 17\n'
                         'fi\n'
                         'printf "#!/bin/sh\\necho new docket\\n" > "$cli.new"\n'
                         'chmod +x "$cli.new"\nmv "$cli.new" "$cli"\n')
        cargo.chmod(0o755)
        env = patch.dict(os.environ, HOME=str(self.home.resolve()),
                         XDG_CONFIG_HOME=str(self.home.resolve() / '.config'),
                         PATH=f'{self.tools}:{os.environ["PATH"]}')
        env.start()
        self.addCleanup(env.stop)

    def linux_install(self, *args):
        script = Path(__file__).with_name('install.py')
        return subprocess.run([sys.executable, script, *args], text=True, capture_output=True)

    def enrollment(self):
        root = self.home / '.local/share/docket/updater'
        enroll(root, desktop={'name': 'desktop', 'id': 'desk-1'}, alias='viewer-7')
        return root / 'enrollment.json'

    def linux_timer(self):
        timer = self.home / '.config/systemd/user/docket-updater.timer'
        timer.parent.mkdir(parents=True)
        timer.write_text('# managed by docket updater schedule\n[Timer]\n')
        return timer

    def mac_job(self):
        job = self.home / 'Library/LaunchAgents/org.docketapp.docket-updater.plist'
        job.parent.mkdir(parents=True)
        job.write_bytes(plistlib.dumps({'Label': 'org.docketapp.docket-updater'}))
        return job

    def mac_command(self, *args):
        if args[0] == 'cargo':
            subprocess.run(args, check=True)
        if args[-1] == '--version':
            return subprocess.check_output(args, text=True).strip()
        return '' if args[:2] == ('git', 'status') else 'abcdef'

    def legacy_install(self, root, *, with_app=False):
        paths = {'bin/docket': self.cli}
        if with_app:
            paths['Docket.app'] = self.app
        generation = root / ('build-' + '1' * 32)
        current = root / 'current'
        current.symlink_to(generation.name)
        (generation / 'bin').mkdir(parents=True)
        self.cli.unlink()
        old_cli = generation / 'bin/docket'
        old_cli.write_text('#!/bin/sh\necho previous docket\n')
        old_cli.chmod(0o755)
        if with_app:
            contents = generation / 'Docket.app/Contents'
            (contents / 'MacOS').mkdir(parents=True)
            (contents / 'Info.plist').write_bytes(plistlib.dumps({
                'DocketManaged': True, 'CFBundleIdentifier': 'org.docketapp.Docket'}))
            (contents / 'MacOS/Docket').write_bytes(old_cli.read_bytes())
        for name, path in paths.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.symlink_to(current / name)
        (root / 'install.json').write_text(json.dumps({
            'version': 1, 'builds': {generation.name: []}, 'current': generation.name,
            'bindings': {'links': {str(path): str(current / name) for name, path in paths.items()},
                         'previous': {}, 'menu': None}}))
        return old_cli

    def test_linux_install_withdraws_old_updates_and_leaves_settings_alone(self):
        record = self.enrollment()
        old_cli = self.legacy_install(record.parent)
        timer = self.linux_timer()
        unrelated = timer.with_name('docket-updater-login.service')
        unrelated.write_text('[Unit]\nDescription=Not Docket managed\n')
        settings = self.home / '.config/docket/config.toml'
        settings.write_text('# existing settings\n')
        status = record.with_name('schedule-status.json')

        for _ in range(2):
            # The second run must also clear stale status without an enrollment.
            status.write_text('{"version":1,"status":"retry","failure_stage":"build"}')
            result = self.linux_install()
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(result.stderr, '')
            self.assertFalse(timer.exists())
            self.assertFalse(record.exists())
            self.assertFalse(status.exists())
            self.assertTrue(unrelated.exists())
            self.assertEqual(settings.read_text(), '# existing settings\n')
            self.assertFalse(self.cli.is_symlink())
            self.assertEqual(subprocess.check_output([self.cli, '--version'], text=True), 'new docket\n')
            self.assertEqual(subprocess.check_output([old_cli], text=True), 'previous docket\n')

    def test_linux_install_warns_but_continues_when_systemd_fails(self):
        record = self.enrollment()
        timer = self.linux_timer()
        systemctl = self.tools / 'systemctl'
        systemctl.write_text('#!/bin/sh\nexit 1\n')
        systemctl.chmod(0o755)
        stderr = io.StringIO()
        with patch('schedule_os.is_real_home', return_value=True), patch.object(sys, 'argv', ['install.py']):
            with redirect_stderr(stderr):
                self.assertEqual(linux_install_main(), 0)
        self.assertIn('could not fully remove automatic Docket updates', stderr.getvalue())
        self.assertIn('systemctl', stderr.getvalue())
        self.assertTrue(timer.exists())
        self.assertFalse(record.exists())
        self.assertEqual(subprocess.check_output([self.cli], text=True), 'new docket\n')

    def test_linux_install_refuses_a_link_without_the_updater_binding(self):
        record = self.enrollment()
        old_cli = self.legacy_install(record.parent)
        (record.parent / 'install.json').unlink()
        result = self.linux_install()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('Refusing to replace linked', result.stderr)
        self.assertTrue(self.cli.is_symlink())
        self.assertEqual(subprocess.check_output([old_cli], text=True), 'previous docket\n')

    def test_mac_install_distinguishes_unloaded_agent_from_failed_bootout(self):
        record = self.enrollment()
        job = self.mac_job()
        launchctl = self.tools / 'launchctl'
        launchctl.write_text('#!/bin/sh\nif [ "$1" = bootout ]; then exit 5; fi\nexit "$PRINT_STATUS"\n')
        launchctl.chmod(0o755)
        for status in ('0', '113'):
            with (patch('schedule_os.is_real_home', return_value=True),
                  patch.dict(os.environ, PRINT_STATUS=status), redirect_stderr(io.StringIO()) as stderr):
                install(self.app, self.cargo_root, self.mac_command)
            self.assertFalse(record.exists())
            if status == '0':
                self.assertIn('could not fully remove automatic Docket updates', stderr.getvalue())
                self.assertTrue(job.exists())
            else:
                self.assertEqual(stderr.getvalue(), '')
                self.assertFalse(job.exists())
            self.assertEqual(subprocess.check_output([self.cli], text=True), 'new docket\n')

    def test_mac_install_withdraws_updates_and_takes_over_updater_links(self):
        record = self.enrollment()
        old_cli = self.legacy_install(record.parent, with_app=True)
        job = self.mac_job()

        def fail_verification(*args):
            if args[:2] == ('/usr/bin/codesign', '--verify'):
                raise OSError('fixture signing failed')
            return self.mac_command(*args)

        with self.assertRaisesRegex(OSError, 'fixture signing failed'):
            install(self.app, self.cargo_root, fail_verification)
        self.assertTrue(self.app.is_symlink())
        self.assertTrue(self.cli.is_symlink())
        self.assertEqual(subprocess.check_output([self.cli], text=True), 'previous docket\n')

        for _ in range(2):
            install(self.app, self.cargo_root, self.mac_command)
            self.assertFalse(self.cli.is_symlink())
            self.assertFalse(self.app.is_symlink())
            self.assertFalse(job.exists())
            self.assertFalse(record.exists())
            binary = self.app / 'Contents/MacOS/Docket'
            self.assertEqual(subprocess.check_output([binary], text=True), 'new docket\n')
            self.assertEqual(subprocess.check_output([old_cli], text=True), 'previous docket\n')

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
        self.assertEqual(subprocess.check_output([self.cli], text=True), 'new docket\n')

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
                self.assertEqual(subprocess.check_output([self.cli], text=True), 'new docket\n')
                self.assertFalse((self.home / '.local/share/docket/updater').exists())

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

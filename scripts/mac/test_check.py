import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


DEFAULT = [
    'rustup update stable --no-self-update',
    'rustup default stable',
    'rustc -Vv',
    'xcodebuild -version',
    'xcrun --sdk macosx --show-sdk-path',
    'xcrun --sdk macosx metal --version',
    'xcrun --sdk macosx metal --version',
    'xcrun --sdk macosx --find metallib',
    'cargo build --locked -p docket-cli',
    'target/debug/docket show docket-lqi',
    'cargo build --locked -p docket-cli --no-default-features --target-dir target/cli',
    'target/cli/debug/docket show docket-lqi',
    'python3 -B -m unittest discover -s scripts -p test_enrollment.py',
    'python3 -B scripts/updater_checks.py'
    ' ScheduleRollout.test_enrolled_launch_agent_checks_in_under_default_path'
    ' ScheduleRollout.test_launch_agent_reaches_cargo_under_default_path'
    ' ScheduleRollout.test_failed_scheduled_build_logs_the_command_and_safe_diagnostics'
    ' ScheduleRollout.test_legacy_mac_enrollment_without_cargo_explains_how_to_recover'
    ' ScheduleRollout.test_scheduled_poll_explains_missing_enrollment_prerequisites'
    ' ScheduleRollout.test_unverified_sha_not_in_published_integration_history_rejected'
    ' Rollout.test_mac_refuses_ancestor_even_when_installed_cli_was_reviewed'
    ' Rollout.test_mac_accepts_a_descendant_of_the_reviewed_install'
    ' Rollout.test_mac_refuses_when_installed_history_is_unavailable'
    ' Rollout.test_mac_reports_a_hand_install_once_without_running_or_replacing_it',
    'cargo test --workspace --locked --no-run',
    'cargo test --locked -p docket-platform --features window',
    'cargo test --locked -p docket-core --test herdr_snapshot',
]
EXTRA = [
    'cargo test --locked -p docket-core',
    'cargo test --locked -p docket-cli --no-default-features --target-dir target/cli',
    'cargo test --locked -p docket-window',
]


class MacCheck(unittest.TestCase):
    def check(self, *args, fail='', status=0):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            script = root / 'scripts/mac/check.sh'
            script.parent.mkdir(parents=True)
            shutil.copy(Path(__file__).with_name('check.sh'), script)
            for name in ('cargo', 'rustup', 'rustc', 'xcodebuild', 'xcrun', 'python3',
                         'target/debug/docket', 'target/cli/debug/docket'):
                tool = root / name
                tool.parent.mkdir(parents=True, exist_ok=True)
                tool.write_text('''#!/bin/sh
[ "$CARGO_BUILD_WARNINGS" = deny ] || exit 2
if [ "$2" = scripts/updater_checks.py ]; then
    [ "$DOCKET_TEST_CLI" = "$PWD/target/cli/debug/docket" ] || exit 2
fi
cmd="${0#"$ROOT/"} $*"
echo "$cmd" >> "$ROOT/log"
[ "$cmd" != "$FAIL" ]
''')
                tool.chmod(0o755)
            result = subprocess.run([script, *args], cwd=root,
                                    env=dict(os.environ, ROOT=tmp, FAIL=fail, PATH=tmp + ':/usr/bin:/bin'),
                                    text=True, capture_output=True, check=False)
            self.assertEqual(result.returncode, status, result)
            return (root / 'log').read_text().splitlines(), result.stdout

    def test_default_and_full(self):
        for args, commands, steps in [((), DEFAULT, 7), (('--full',), DEFAULT + EXTRA, 10)]:
            calls, output = self.check(*args)
            self.assertEqual(calls, commands)
            self.assertEqual(output.count('PASS:'), steps)

    def test_failed_build_skips_smoke_and_dependents_but_not_full_suites(self):
        calls, output = self.check('--full', fail=DEFAULT[8], status=1)
        self.assertEqual(calls, DEFAULT[:9] + EXTRA)
        self.assertIn('FAIL: Build the window', output)
        self.assertEqual(output.count('SKIP:'), 5)

    def test_platform_failure_fails_default_run(self):
        calls, output = self.check(fail=DEFAULT[-2], status=1)
        self.assertEqual(calls, DEFAULT[:-1])
        self.assertIn('FAIL: Platform tests', output)

    def test_herdr_snapshot_failure_fails_default_run(self):
        calls, output = self.check(fail=DEFAULT[-1], status=1)
        self.assertEqual(calls, DEFAULT)
        self.assertIn('FAIL: Herdr snapshot timing and history', output)

    def test_full_failure_survives_later_success(self):
        calls, output = self.check('--full', fail=EXTRA[0], status=1)
        self.assertEqual(calls, DEFAULT + EXTRA)
        self.assertIn('FAIL: Core tests', output)
        self.assertIn('PASS: Window tests', output)

    def test_missing_metal_downloads_then_requires_recheck(self):
        calls, output = self.check(fail=DEFAULT[5], status=1)
        self.assertEqual(calls, DEFAULT[:6] + ['xcodebuild -downloadComponent MetalToolchain', DEFAULT[6]])
        self.assertIn('FAIL: Check Rust', output)

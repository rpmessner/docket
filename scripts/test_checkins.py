import base64
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

import updater_checkins
from updater_hc import DesktopUnreachable, MalformedReceipt, exec_json


OLD = '8f3c2a1000000000000000000000000000000001'
NEW = 'c7e4a92000000000000000000000000000000002'
TOKEN = 'a' * 32
DESKTOP = dict(name='desktop', id='desk-1')


class LiveHcExecTests(unittest.TestCase):
    def test_local_exec_stdio_contract(self):
        hc = shutil.which('hc')
        if hc is None:
            self.skipTest('hc is not installed; cannot check the live exec contract')

        # Extend Dispatch's sk-d0k contract (tested with hc 0.1.23): the same
        # shell reply pattern proves stdin reached the child, not just the CLI.
        command = ['sh', '-c', 'while IFS= read -r line; do printf "received: %s\\n" "$line"; done; '
                   'printf "diagnostic\\n" >&2']
        payload = 'made-up-payload\n'
        raw = subprocess.check_output([hc, 'exec', '--json', '--timeout', '5', '--', *command],
                                      input=payload, text=True, timeout=10)
        without_stdin = json.loads(raw)
        self.assertEqual(without_stdin['code'], 0)
        self.assertEqual(without_stdin['stdout'], '')
        self.assertEqual(without_stdin['stderr'], 'ZGlhZ25vc3RpYwo=')

        reply = exec_json(hc, command, timeout=5, input_text=payload)
        self.assertEqual(reply['code'], 0)
        for stream, expected in [('stdout', b'received: made-up-payload\n'), ('stderr', b'diagnostic\n')]:
            with self.subTest(stream=stream):
                self.assertEqual(reply[stream], expected)


class CheckinsTests(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory(prefix='checkin viewer ')
        self.addCleanup(scratch.cleanup)
        self.root = Path(scratch.name).resolve() / 'updater'
        self.root.mkdir(mode=0o700, parents=True)

    def test_enrollment_id_never_leaks_raw_token_and_changes_on_reenroll(self):
        eid = updater_checkins.enrollment_id(TOKEN)
        self.assertEqual(len(eid), 32)
        self.assertNotEqual(eid, TOKEN)
        self.assertNotEqual(eid, updater_checkins.enrollment_id('b' * 32))

    def test_build_report_emits_only_sanitized_fields_and_rejects_invalid(self):
        eid = updater_checkins.enrollment_id(TOKEN)
        report = updater_checkins.build_report(
            alias='birch-mac',
            enrollment_id=eid,
            generation=15,
            target_sha=NEW,
            running_sha=OLD,
            window_open=True,
            stage='failed',
            error_code='build',
            observed_at='2026-12-17T20:01:00Z',
            attempt_id='att-1',
        )
        self.assertEqual(
            set(report.keys()),
            {'version', 'alias', 'enrollment_id', 'attempt_id', 'generation',
             'target_sha', 'running_sha', 'observed_at', 'window_open', 'stage', 'error_code'},
        )
        self.assertEqual(report['version'], 1)
        self.assertEqual(report['error_code'], 'build')

        current = updater_checkins.build_report(
            alias='cedar-mac',
            enrollment_id=eid,
            generation=15,
            target_sha=NEW,
            running_sha=NEW,
            window_open=False,
            stage='current',
            observed_at='2026-12-17T20:02:00Z',
            attempt_id='att-2',
        )
        self.assertNotIn('error_code', current)

        with self.assertRaises(ValueError):
            updater_checkins.build_report(
                alias='../bad',
                enrollment_id=eid,
                generation=15,
                target_sha=NEW,
                running_sha=NEW,
                window_open=True,
                stage='current',
            )
        with self.assertRaises(ValueError):
            updater_checkins.build_report(
                alias='birch-mac',
                enrollment_id=eid,
                generation=15,
                target_sha=NEW,
                running_sha=OLD,
                window_open=True,
                stage='failed',
                error_code='arbitrary log message with /home/user/secret',
            )

    def test_report_allows_an_unknown_running_revision(self):
        eid = updater_checkins.enrollment_id(TOKEN)
        report = updater_checkins.build_report(
            alias='birch-mac', enrollment_id=eid, generation=15, target_sha=NEW,
            running_sha=None, window_open=True, stage='building',
            observed_at='2026-12-17T20:01:00Z', attempt_id='att-n',
        )
        self.assertIn('running_sha', report)
        self.assertIsNone(report['running_sha'])
        with self.assertRaises(ValueError):
            updater_checkins.build_report(
                alias='birch-mac', enrollment_id=eid, generation=15, target_sha=NEW,
                running_sha='nothex', window_open=True, stage='building',
            )

    def test_unsent_failure_persists_with_0600_and_retries_after_recovery(self):
        eid = updater_checkins.enrollment_id(TOKEN)
        queue = updater_checkins.PendingReports(self.root)
        fail_14 = updater_checkins.build_report(
            alias='birch-mac',
            enrollment_id=eid,
            generation=14,
            target_sha=OLD,
            running_sha=OLD,
            window_open=True,
            stage='failed',
            error_code='build',
            observed_at='2026-12-17T19:50:00Z',
            attempt_id='att-a',
        )

        def offline(_desktop, _report):
            raise DesktopUnreachable('offline')

        self.assertFalse(queue.deliver(DESKTOP, fail_14, offline))
        path = self.root / 'pending-reports.json'
        self.assertTrue(path.is_file())
        self.assertEqual(path.stat().st_mode & 0o777, 0o600)
        self.assertEqual(len(queue.load()), 1)

        sent = []
        ok_15 = updater_checkins.build_report(
            alias='birch-mac',
            enrollment_id=eid,
            generation=15,
            target_sha=NEW,
            running_sha=NEW,
            window_open=True,
            stage='current',
            observed_at='2026-12-17T20:00:00Z',
            attempt_id='att-b',
        )

        def online(_desktop, report):
            sent.append(report)
            return dict(version=1, outcome='accepted')

        self.assertTrue(queue.deliver(DESKTOP, ok_15, online))
        # Fresh gen 15 Current sent first, then queued gen 14 failure retried even after recovery.
        self.assertEqual([r['attempt_id'] for r in sent], ['att-b', 'att-a'])
        self.assertEqual(queue.load(), [])

    def test_send_desktop_checkin_checks_pinned_desktop_and_uses_herdr_exec_stdin(self):
        eid = updater_checkins.enrollment_id(TOKEN)
        report = updater_checkins.build_report(
            alias='cedar-mac',
            enrollment_id=eid,
            generation=15,
            target_sha=NEW,
            running_sha=NEW,
            window_open=True,
            stage='current',
            observed_at='2026-12-17T20:00:00Z',
            attempt_id='att-1',
        )
        captured = self.root / 'captured.json'
        reply_file = self.root / 'reply.json'
        ack_json = b'{"version":1,"outcome":"accepted","alias":"cedar-mac","generation":15,"stage":"current"}'
        reply = dict(code=0, timed_out=False, truncated=False, signal=None,
                     stdout=base64.b64encode(ack_json).decode('ascii'), stderr='')
        reply_file.write_text(json.dumps(reply))
        hc = self.root / 'hc'
        hc.write_text(f'''#!/usr/bin/env python3
import json, sys
from pathlib import Path
if sys.argv[1:4] == ['machine', 'ls', '--json']:
    print(json.dumps({{"machines": [{{"name": "desktop", "id": "desk-1", "state": "connected"}}]}}))
    sys.exit(0)
assert sys.argv[1:] == ['exec', '--on', 'desktop', '-i', '--json', '--timeout', '15',
                        '--', 'docket', 'updater', 'check-in', '--json']
body = sys.stdin.read()
with open({str(captured)!r}, 'w') as f:
    f.write(body)
print(Path({str(reply_file)!r}).read_text())
''')
        hc.chmod(0o755)
        ack = updater_checkins.send_desktop_checkin(DESKTOP, report, hc=str(hc))
        self.assertEqual(ack['outcome'], 'accepted')
        self.assertEqual(json.loads(captured.read_text()), report)

        # Wrong desktop identity is rejected rather than sent.
        with self.assertRaises(MalformedReceipt):
            updater_checkins.send_desktop_checkin(dict(name='desktop', id='wrong-id'), report, hc=str(hc))

        reply_file.write_text(json.dumps(dict(reply, stdout='not base64!')))
        with self.assertRaisesRegex(MalformedReceipt, 'stdout encoding'):
            updater_checkins.send_desktop_checkin(DESKTOP, report, hc=str(hc))

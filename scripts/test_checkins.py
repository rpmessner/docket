import json
import os
from pathlib import Path
import tempfile
import unittest

import enrollment
import updater_checkins
from updater_schedule import DesktopUnreachable, MalformedReceipt


OLD = '8f3c2a1000000000000000000000000000000001'
NEW = 'c7e4a92000000000000000000000000000000002'
TOKEN = 'a' * 32
DESKTOP = dict(name='desktop', id='desk-1')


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
        hc = self.root / 'hc'
        hc.write_text(f'''#!/usr/bin/env python3
import json, sys
if sys.argv[1:4] == ['machine', 'ls', '--json']:
    print(json.dumps({{"machines": [{{"name": "desktop", "id": "desk-1", "state": "connected"}}]}}))
    sys.exit(0)
assert sys.argv[1:3] == ['exec', '--on']
assert sys.argv[3] == 'desktop'
assert sys.argv[-4:] == ['docket', 'updater', 'check-in', '--json']
body = sys.stdin.read()
with open({str(captured)!r}, 'w') as f:
    f.write(body)
print(json.dumps({{"code": 0, "timed_out": False, "truncated": False, "signal": None,
                   "stdout": json.dumps({{"version": 1, "outcome": "accepted", "alias": "cedar-mac", "generation": 15, "stage": "current"}}),
                   "stderr": ""}}))
''')
        hc.chmod(0o755)
        ack = updater_checkins.send_desktop_checkin(DESKTOP, report, hc=str(hc))
        self.assertEqual(ack['outcome'], 'accepted')
        self.assertEqual(json.loads(captured.read_text()), report)

        # Wrong desktop identity is rejected rather than sent.
        with self.assertRaises(MalformedReceipt):
            updater_checkins.send_desktop_checkin(dict(name='desktop', id='wrong-id'), report, hc=str(hc))

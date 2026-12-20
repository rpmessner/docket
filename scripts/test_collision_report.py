"""Replay the audit at the same report boundary used for local records."""
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import collision_report as report


START = '2026-12-20T00:00:00Z'
END = '2026-12-21T00:00:00Z'
AT = '2026-12-20T02:00:00Z'
URL = 'https://github.com/example/project/pull/10'
TARGET = {'repo': 'example/project', 'branch': 'main'}


def line(event, at, verdict=None, ticket='demo-abc'):
    row = {'project': 'demo', 'ticket': ticket, 'job': 'new', 'event': event, 'at': at}
    if verdict:
        row['collision'] = {'target': TARGET, 'verdict': {'kind': verdict}}
    return row


class ReportTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.project = report.Project('demo', 'example/project', Path(temp.name), 'main')
        self.start = report.instant(START)
        self.end = report.instant(END)

    def report(self, history=(), sends=()):
        return report.project_report(self.project, self.start, self.end, history, sends)

    def git(self, *args):
        return subprocess.check_output(
            ['git', '-C', str(self.project.path), *args], text=True,
            stderr=subprocess.PIPE,
        ).strip()

    def test_counts_conflict_heads_and_distinct_prs_with_a_matching_landed_denominator(self):
        self.git('init', '-b', 'main')
        self.git('config', 'user.name', 'Pilot Fixture')
        self.git('config', 'user.email', 'pilot@example.invalid')
        self.git('commit', '--allow-empty', '--date', AT, '-m', 'Root')
        self.git('switch', '-c', 'feature')
        self.git('commit', '--allow-empty', '-m', 'Change')
        self.git('switch', 'main')
        self.git('merge', '--no-ff', '-m', 'Merge pull request #10 from example/feat/demo-abc-work', 'feature')
        self.git('update-ref', 'refs/remotes/origin/main', 'HEAD')
        # Use the merge commit's actual committer time, not its author time.
        self.start = report.instant('2000-01-01T00:00:00Z')
        self.end = report.instant('2099-01-01T00:00:00Z')
        first = dict(pull=URL, head='a' * 40, at=AT, conflicts_with='main')
        sends = [first, dict(first), dict(first, head='b' * 40),
                 dict(first, head='c' * 40, conflicts_with=None),
                 dict(first, head='d' * 40, conflicts_with='release')]
        metrics = self.report(sends=sends)['merges']
        self.assertEqual(metrics['conflict_send_backs'], 2)
        self.assertEqual(metrics['distinct_sent_back_prs'], 1)
        self.assertEqual(metrics['landed_prs'], 1)
        self.assertEqual(metrics['send_backs_per_100_landed'], 200)
        self.assertEqual(metrics['tip_merge_share_percent'], 0)

        self.git('switch', '-c', 'second')
        self.git('commit', '--allow-empty', '-m', 'Second change')
        self.git('switch', 'main')
        self.git('commit', '--allow-empty', '-m', 'Target advances')
        self.git('switch', 'second')
        self.git('merge', '--no-ff', '-m', 'Merge target into second', 'main')
        self.git('switch', 'main')
        self.git('merge', '--no-ff', '-m', 'Merge pull request #11 from example/feat/demo-bcd-work', 'second')
        self.git('update-ref', 'refs/remotes/origin/main', 'HEAD')
        metrics = self.report(sends=sends)['merges']
        self.assertEqual(metrics['tip_merge_share_percent'], 50)

    def test_cli_starts_a_project_at_its_first_scored_grant_and_caps_its_window(self):
        history = self.project.path / 'docket' / 'wait-history.jsonl'
        history.parent.mkdir()
        history.write_text('\n'.join(map(json.dumps, [
            line('granted', START), line('collision', '2026-12-20T01:00:00Z', 'clear'),
            line('granted', AT, 'exact_overlap'),
            dict(line('collision', AT), collision={'invalid': True}),
        ])).replace('2026-', '2020-'))
        output = subprocess.check_output([
            sys.executable, report.__file__, '--docket-root', str(self.project.path),
            '--project', 'demo', 'example/project', str(self.project.path), 'main',
            '--from', START.replace('2026-', '2020-'), '--until', '2020-12-23T00:00:00Z', '--days', '1',
            '--first-grant', 'demo', '--scoring-rule', 'rule-1', '--merge-policy', 'policy-1',
        ], env=dict(os.environ, XDG_DATA_HOME=str(self.project.path)))
        result = json.loads(output)
        self.assertEqual(result['scoring_rule'], 'rule-1')
        self.assertEqual(result['merge_policy'], 'policy-1')
        self.assertTrue(any('1 malformed wait lines skipped' in error for error in result['problems']))
        entry = result['projects']['demo']
        self.assertEqual(entry['window_start'], '2020-12-20T02:00:00+00:00')
        self.assertEqual(entry['window_end_exclusive'], '2020-12-21T02:00:00+00:00')
        self.assertEqual(entry['scoring']['scored_grants'], 1)
        self.assertEqual(entry['scoring']['unscored_grants'], 0)

    def test_missing_inputs_are_not_zero_counts(self):
        result = self.report(history=None, sends=None)
        self.assertIsNone(result['merges']['landed_prs'])
        self.assertIsNone(result['merges']['conflict_send_backs'])
        self.assertIsNone(result.get('scoring', {}).get('unknowns'))
        self.assertIn('scoring', result)
        self.assertIsNone(result['scoring']['idle_slot_time_with_other_eligible_work'])
        self.assertIsNone(result['conflict_audit'])

    def test_waits_measure_to_first_clear_and_exclude_incomplete_episodes(self):
        history = [line('granted', AT, 'exact_overlap'),
                   line('started', AT, 'exact_overlap'),
                   line('collision', '2026-12-20T02:03:00Z', 'unknown_footprint'),
                   line('collision', '2026-12-20T02:05:00Z', 'clear'),
                   line('granted', AT, 'exact_overlap', 'demo-def'),
                   line('left', '2026-12-20T02:01:00Z', ticket='demo-def')]
        result = self.report(history=history)['scoring']
        self.assertEqual(result['hypothetical_waits'], {
            'observed_clear': 1, 'censored': 1, 'median_seconds': 300, 'p90_seconds': 300,
        })
        self.assertEqual(result['unknowns']['observations'], 1)

    def test_no_observations_marks_measurement_missing_even_with_legacy_wait_events(self):
        result = self.report(history=[line('granted', AT)])['scoring']
        self.assertIsNone(result['hypothetical_waits'])
        self.assertIsNone(result['unknowns'])
        self.assertEqual(result['unscored_grants'], 1)

    def test_conflict_audit_uses_the_first_start_not_the_later_fix_verdict(self):
        history = [line('started', AT, 'clear'),
                   line('started', '2026-12-20T03:00:00Z', 'exact_overlap')]
        pin = {'url': URL, 'headRefOid': 'a' * 40, 'headRefName': 'feat/demo-abc-work'}
        history.append({'project': '', 'at': '2026-12-20T04:00:00Z',
                        'collision_roster': {'target': TARGET, 'pulls': [{'pin': pin}]}})
        sends = [dict(pull=URL, head='a' * 40, at='2026-12-20T05:00:00Z', conflicts_with='main')]
        audit = self.report(history, sends)['conflict_audit']
        self.assertEqual(audit['observed_misses'], 1)
        self.assertEqual(audit['records'][0]['start_verdict'], 'clear')
        self.assertEqual(audit['records'][0]['start_at'], AT)

    def test_sample_trials_both_heads_against_recorded_tip_without_writing_to_repo(self):
        self.git('init', '-b', 'main')
        self.git('config', 'user.name', 'Pilot Fixture')
        self.git('config', 'user.email', 'pilot@example.invalid')
        file = self.project.path / 'shared.txt'
        file.write_text('before\n')
        self.git('add', 'shared.txt')
        self.git('commit', '-m', 'Base')
        tip = self.git('rev-parse', 'HEAD')
        self.git('switch', '-c', 'candidate')
        file.write_text('candidate\n')
        self.git('commit', '-am', 'Candidate')
        head = self.git('rev-parse', 'HEAD')
        self.git('switch', '-c', 'blocker', 'main')
        file.write_text('blocker\n')
        self.git('commit', '-am', 'Blocker')
        blocker = self.git('rev-parse', 'HEAD')
        objects = self.project.path / '.git' / 'objects'
        before = sorted(objects.rglob('*'))
        grant = line('granted', AT, 'exact_overlap')
        grant['collision'].update(tip=tip, verdict={'kind': 'exact_overlap', 'blockers': [
            {'source': 'demo-def', 'head': blocker, 'paths': ['shared.txt']},
        ]})
        pin = {'url': URL, 'headRefOid': head, 'headRefName': 'feat/demo-abc-work'}
        mark = {'project': '', 'at': '2026-12-20T04:00:00Z',
                'collision_roster': {'target': TARGET, 'pulls': [{'pin': pin}]}}
        sample = self.report([grant, mark])['trial_merge_sample']
        self.assertEqual(sample['pairs'][0]['result'], 'conflict_after_blocker')
        self.assertEqual(sample['pairs'][0]['candidate_head'], head)
        self.assertEqual(sorted(objects.rglob('*')), before)
        missing = self.report([grant])['trial_merge_sample']
        self.assertEqual(missing['pairs_without_later_candidate_pin'], 1)
        self.assertEqual(missing['pairs'], [])

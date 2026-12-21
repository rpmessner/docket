"""Capacity evidence through the offline report's CLI, without a live docket."""
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import collision_report as report


AT = '2020-12-20T02:00:'
TARGET = {'repo': 'example/project', 'branch': 'main'}


def candidate(ticket, score='clear', exclusion='project_cap'):
    return {'ticket': ticket, 'project': 'demo', 'job': 'new', 'go_at': AT + '00Z',
            'priority': 1, 'size': 'small', 'unblocks': 0, 'score': score, 'exclusion': exclusion}


def grant(ticket):
    return {'ticket': ticket, 'project': 'demo', 'job': 'new', 'slot': 'shared', 'why': 'room'}


def snapshot(second, **fields):
    return {'version': 1, 'at': AT + f'{second:02}Z', 'total': 3, 'lending': True,
            'projects': [{'project': 'demo', 'target': TARGET, 'cap': 1,
                          'parked': False, 'paused': False, 'last_start': None}],
            'occupants': [{'ticket': 'demo-running', 'project': 'demo'}],
            'candidates': [], 'free_before': 2, 'free_after': 2, 'grants': [],
            'counterfactual': {'free_after': 2, 'grants': []}, **fields}


class CapacityReportTest(unittest.TestCase):
    def run_report(self, rows=(), start=AT + '00Z', end=AT + '30Z', runs=()):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory, 'docket', 'wait-capacity')
            path.mkdir(parents=True)
            if rows:
                path.joinpath('2020-12-20.jsonl').write_text(''.join(json.dumps(row) + '\n' for row in rows))
            if runs:
                # The current run has no closing newline while reads extend it.
                path.joinpath('2020-12-20.runs').write_text('\n'.join(
                    f'{row["at"]}\t{json.dumps(dict(row, version=2))}\t{gaps}' for row, gaps in runs
                ))
            output = subprocess.check_output([
                sys.executable, report.__file__, '--docket-root', directory,
                '--project', 'demo', 'example/project', directory, 'main',
                '--from', start, '--until', end, '--scoring-rule', 'test', '--merge-policy', 'test',
            ], env=dict(os.environ, XDG_DATA_HOME=directory))
            return json.loads(output)

    def test_idle_slot_seconds_use_consecutive_reads_with_a_waiting_candidate(self):
        rows = [snapshot(0, candidates=[candidate('demo-waiting')]),
                snapshot(3), snapshot(6)]
        result = self.run_report(rows)['projects']['demo']['scoring']
        idle = result['idle_slot_time_with_other_eligible_work']
        self.assertEqual((idle and idle['slot_seconds'], idle and idle['covered_seconds']), (3, 6))

    def test_counterfactual_names_the_replacement_for_a_collision_block(self):
        rows = [snapshot(0, total=2, free_before=1, free_after=0, grants=[grant('demo-overlap')],
                         projects=[dict(snapshot(0)['projects'][0], cap=2)],
                         candidates=[candidate('demo-overlap', 'exact_overlap', None),
                                     candidate('demo-clear', exclusion='no_free_slot')],
                         counterfactual={'free_after': 0, 'grants': [grant('demo-clear')]}),
                snapshot(3)]
        result = self.run_report(rows)['projects']['demo']['scoring']
        alternate = result.get('capacity_counterfactual')
        self.assertEqual(alternate and alternate['replacement_grant_reads'], {'demo-clear': 1})
        self.assertEqual(alternate['displaced_grant_reads'], {'demo-overlap': 1})

    def test_report_clips_duration_and_does_not_bridge_a_gap_or_unknown_version(self):
        waiting = [candidate('demo-waiting')]
        rows = [snapshot(0, candidates=waiting), snapshot(3, candidates=waiting),
                snapshot(6, version=2), snapshot(9), snapshot(20, candidates=waiting),
                snapshot(23, candidates=waiting)]
        result = self.run_report(rows, start=AT + '01Z', end=AT + '22Z')
        self.assertTrue(any('1 malformed or unsupported capacity snapshots' in s for s in result['problems']))
        idle = result['projects']['demo']['scoring']['idle_slot_time_with_other_eligible_work']
        self.assertEqual(idle, {'reads': 3, 'idle_reads': 2, 'covered_seconds': 4, 'slot_seconds': 4})

    def test_compact_runs_preserve_read_counts_and_do_not_bridge_downtime(self):
        with_work = [candidate('demo-waiting')]
        # Observations at 0, 2, 6, 6, 9; then nothing until 20 and 23.
        runs = [(snapshot(0, candidates=with_work), '2403'),
                (snapshot(20, candidates=with_work), '3')]
        result = self.run_report(runs=runs, start=AT + '01Z', end=AT + '22Z')
        idle = result['projects']['demo']['scoring']['idle_slot_time_with_other_eligible_work']
        self.assertEqual(idle, {'reads': 5, 'idle_reads': 5, 'covered_seconds': 10, 'slot_seconds': 10})

    def test_enforced_reads_do_not_count_as_counterfactual_coverage(self):
        result = self.run_report(runs=[(snapshot(0), '3'),
                                       (snapshot(6, counterfactual=None), '33')])
        scoring = result['projects']['demo']['scoring']
        self.assertEqual(scoring['idle_slot_time_with_other_eligible_work']['covered_seconds'], 12)
        self.assertEqual(scoring['capacity_counterfactual']['reads'], 2)
        self.assertEqual(scoring['capacity_counterfactual']['covered_seconds'], 3)

    def test_bad_delta_does_not_bridge_two_otherwise_close_runs(self):
        waiting = [candidate('demo-waiting')]
        runs = [(snapshot(0, candidates=waiting), '2'), (snapshot(3), 'x'), (snapshot(5), '1')]
        result = self.run_report(runs=runs)
        self.assertTrue(any('1 malformed or unsupported capacity snapshots' in s for s in result['problems']))
        idle = result['projects']['demo']['scoring']['idle_slot_time_with_other_eligible_work']
        self.assertEqual(idle, {'reads': 4, 'idle_reads': 2, 'covered_seconds': 3, 'slot_seconds': 2})

    def test_one_read_reports_counts_but_no_duration(self):
        result = self.run_report([snapshot(0, candidates=[candidate('demo-waiting')])])
        idle = result['projects']['demo']['scoring']['idle_slot_time_with_other_eligible_work']
        self.assertEqual(idle, {'reads': 1, 'idle_reads': 1, 'covered_seconds': 0, 'slot_seconds': None})

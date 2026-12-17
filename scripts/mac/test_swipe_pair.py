from contextlib import contextmanager, redirect_stdout
from io import StringIO
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import run

from swipe_pair import summarize
from test_swipe_detail import LIST, TAIL, sample


def trace(*events):
    return [f'docket gesture: {event} +10ms' for event in events]


START = sample('BS-', -1) + trace('track 1')


class Pair(unittest.TestCase):
    def test_callbacks_stay_with_the_begin_that_started_them(self):
        lines = (START + sample('EE-', 0) + TAIL + sample('BS-', 1) + trace(
            'track 2', 'progress 2 B 0.3 0', 'progress 1 E -0.7 0',
            'progress 1 - -1 1', 'progress 2 E 1 1'))
        self.assertEqual(summarize(lines, LIST, LIST),
                         ('11 B-@1EmB+mC+mEB+@2 1:E-=-1 2:B+E+=1', None))

    def test_missing_final_is_not_cancellation(self):
        lines = START + trace('progress 1 X 0 0')
        self.assertEqual(summarize(lines, LIST, LIST), ('11 B-@1 1:X=?', 'pending'))
        for bad in (TAIL, sample('BS-', -1, setting=0), trace('progress 2 - 0 1'),
                    trace('native lines'), trace('native BS- bad 0 1 1')):
            self.assertIsNotNone(summarize(bad, LIST, LIST)[1])

    def test_return_separates_the_two_samples(self):
        with tempfile.TemporaryDirectory() as root:
            log = Path(root) / 'trace'
            log.write_text('docket gesture: enabled +0ms\n')

            @contextmanager
            def window(path, name, trace):
                self.assertEqual(trace, 'pair')
                yield 1, lambda command: LIST, log

            steps = iter([[], [], START + trace('progress 1 E -1 1'),
                          sample('BS-', -1) + trace('track 2', 'progress 2 X 0 1')])

            def reply(prompt):
                with log.open('a') as stream:
                    print(*next(steps), sep='\n', file=stream)

            output = StringIO()
            with patch.object(run, 'window', window), patch('builtins.input', reply), redirect_stdout(output):
                run.swipe_pair(root)
            self.assertIn('back 11 B-@1 1:E-=-1 | reverse 11 B-@2 2:X=0', output.getvalue())

    def test_keeps_reversal_before_lift_and_separates_momentum(self):
        lines = (sample('PS-', 0) + sample('BS-', -1) + trace('track 1')
                 + sample('CM-', -40) + sample('CM-', -8) + sample('CM-', 38)
                 + sample('EE-', 0) + TAIL
                 + trace('progress 1 B -0.1 0', 'progress 1 C -0.4 0',
                         'progress 1 C -0.1 0', 'progress 1 X -0.1 0', 'progress 1 - 0 1'))
        self.assertEqual(summarize(lines, LIST, LIST),
                         ('11 PB-@1C-C+EmB+mC+mE 1:B-C-C+X=0', None))

import contextlib
import io
from pathlib import Path
import runpy
import unittest


class Verdicts(unittest.TestCase):
    def setUp(self):
        mod = runpy.run_path(str(Path(__file__).with_name('verify-merge.py')))
        self.report = mod['report']
        self.parse_linked_model = mod['parse_linked_model']
        self.records_mode = mod['records_mode']
        self.results = {Path('none'): 'deny', Path('first'): 'allow'}
        self.cases = [(repo, 'literal', verdict == 'allow') for repo, verdict in self.results.items()]
        self.sides = {name: [False, True] for name in ('python', 'wrapper', 'pi')}

    def test_linked_model_summary_requires_exact_counts(self):
        self.assertEqual(self.parse_linked_model('running 3 tests\nlinked-model 10080 386\n'), (10080, 386))
        for bad in ('', 'linked-model 10080 387\n', 'linked-model 4032 338\n'):
            with self.subTest(bad=bad):
                with self.assertRaises(RuntimeError):
                    self.parse_linked_model(bad)

    def test_records_guard_is_off_or_exact(self):
        expected = [True, False, True, False]
        self.assertEqual(self.records_mode(expected, [True, False, True, False]), 'enabled')
        self.assertEqual(self.records_mode(expected, [True, False]), 'enabled')
        self.assertEqual(self.records_mode(expected, [False] * 4), 'not enabled')
        for side in ([True, True, True, False], [True, False, False, False], [False, True, False, False]):
            with self.subTest(side=side):
                self.assertEqual(self.records_mode(expected, side), 'mismatch')

    def test_constant_side_is_a_fault_not_discrepancies(self):
        for side in self.sides:
            for value in (True, False):
                with self.subTest(side=side, value=value):
                    out, err = io.StringIO(), io.StringIO()
                    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
                        code = self.report(self.results, self.cases, **{**self.sides, side: [value, value]})
                    self.assertEqual(code, 2)
                    self.assertIn('harness fault', err.getvalue())
                    self.assertIn(side, err.getvalue())
                    self.assertEqual(out.getvalue(), '')

    def test_wrapper_only_disagreement_is_not_hidden(self):
        self.sides['wrapper'].reverse()
        with contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(self.report(self.results, self.cases, **self.sides), 1)
        self.assertIn('2 discrepancies', out.getvalue())

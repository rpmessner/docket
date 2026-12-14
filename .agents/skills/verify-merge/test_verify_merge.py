import contextlib
import io
from pathlib import Path
import runpy
import unittest


class Verdicts(unittest.TestCase):
    def setUp(self):
        self.report = runpy.run_path(str(Path(__file__).with_name('verify-merge.py')))['report']
        self.results = {Path('none'): 'deny', Path('first'): 'allow'}
        self.cases = [(repo, 'literal', verdict == 'allow') for repo, verdict in self.results.items()]
        self.sides = {name: [False, True] for name in ('python', 'wrapper', 'pi')}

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

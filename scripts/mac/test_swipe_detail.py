import unittest

from swipe_detail import judge


LIST = dict(tickets='List', screen='Tickets', history_position=2, history_length=3)
GRAPH = dict(LIST, tickets='Graph')


def sample(phase, x, y=0, bubble=True, setting=1):
    lines = [f'docket gesture: native {phase} {x} {y} {setting} 1 +10ms']
    if bubble:
        lines.append('docket gesture: bubble +10ms')
    return lines


BACK = sample('BS-', 1) + sample('CM-', 40, -2) + sample('EE-', 0)
TAIL = sample('-MB', 10) + sample('-MC', 5) + sample('-ME', 0)


class Detail(unittest.TestCase):
    def test_separates_momentum_and_reports_reversal(self):
        self.assertEqual(judge('back', BACK + TAIL, LIST, LIST),
                         ('back 11 BCE/SMEM+BCE x41:41 y-2 b2/2 h+0', None, 1))
        reverse = BACK[:-2] + sample('CM-', -38) + sample('EE-', 0)
        self.assertEqual(judge('reverse', reverse, LIST, LIST),
                         ('reverse 11 BCE/SME+- x41:3 y-2 b3/3 h+0', None, 1))
        self.assertEqual(judge('reverse', BACK, LIST, LIST)[1], 'reversal')

    def test_history_delta_is_not_a_scroll_count(self):
        row, error, _ = judge('reverse', BACK, LIST, dict(LIST, history_position=4))
        self.assertIn('h+2', row)
        self.assertEqual(error, 'visit')

    def test_bubble_only_counts_nonzero_direct_motion(self):
        pan = sample('BS-', -40, bubble=False) + sample('EE-', 0)
        self.assertEqual(judge('graph', pan + TAIL, GRAPH, GRAPH),
                         ('graph 11 BE/SEM+BCE x-40:-40 y0 b0/1 h+0', None, -1))
        self.assertEqual(judge('graph', pan, GRAPH, GRAPH)[1], 'momentum')
        self.assertEqual(judge('graph', BACK, GRAPH, GRAPH)[1], 'route')
        self.assertEqual(judge('back', pan, LIST, LIST)[1], 'route')

    def test_direction_is_measured_not_assumed(self):
        self.assertEqual(judge('forward', BACK, LIST, LIST, back_sign=1)[1], 'direction')
        self.assertIsNone(judge('forward', BACK, LIST, LIST, back_sign=-1)[1])

    def test_missing_appkit_keeps_gpui_evidence(self):
        lines = sample('?S?', 3, setting='?') + sample('?E?', 0, setting='?')
        row, error, _ = judge('back', lines, LIST, LIST)
        self.assertEqual(error, 'absent')
        self.assertIn('/SE+? x3:3 y0 b1/1', row)

    def test_rejects_missing_native_data_and_setting_mismatch(self):
        for lines in ([], TAIL, BACK + BACK, ['docket gesture: native absent +1ms'],
                      BACK + ['docket gesture: down Back +10ms']):
            self.assertIsNotNone(judge('back', lines, LIST, LIST)[1])
        self.assertEqual(judge('off', BACK, LIST, LIST)[1], 'setting')
        off = sample('BS-', 20, setting=0) + sample('EE-', 0, setting=0)
        self.assertIsNone(judge('off', off, LIST, LIST)[1])

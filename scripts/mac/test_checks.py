import unittest

from checks import control_result, swipe_result


# Capture-phase samples from the window input replays.
BACK = 'docket gesture: down Back Point { x: 34.5px, y: 67.5px } +360ms'
FORWARD = 'docket gesture: down Forward Point { x: 34.5px, y: 67.5px } +368ms'
SCROLL = 'docket gesture: scroll Moved Pixels(Point { x: 2px, y: 0px }) Point { x: 210px, y: 350px } +27ms'


def state(tab, position, pid=11):
    return dict(pid=pid, tickets=tab, screen=tab, history_position=position, history_length=3)


BOARD = state('Dashboard', 0)
TIMELINE = state('Timeline', 1)
LIST = state('List', 2)
GRAPH = state('Graph', 1)
OTHER = state('Dashboard', 0, 22)


class Control(unittest.TestCase):
    def test_only_addressed_window_changes(self):
        def judge(reply=GRAPH, target=GRAPH, peer=OTHER, events='{"pid":11}\n'):
            return control_result((11, 22), (BOARD, OTHER), reply, (target, peer), events)

        self.assertEqual(judge(), 'ok')
        self.assertEqual(judge(reply=OTHER), 'pid')
        self.assertEqual(judge(peer=BOARD), 'pid')
        self.assertEqual(judge(peer=dict(GRAPH, pid=22)), 'peer')
        self.assertEqual(judge(peer=dict(OTHER, history_position=1)), 'peer')
        self.assertEqual(judge(target=BOARD), 'graph')
        self.assertEqual(judge(reply=BOARD), 'graph')
        self.assertEqual(judge(events=''), 'events')
        self.assertEqual(judge(events='{"pid":11}\n{"pid":22}'), 'events')


class Swipes(unittest.TestCase):
    def test_exactly_one_down_and_matching_visit(self):
        self.assertEqual(swipe_result('back1', [SCROLL, BACK], LIST, TIMELINE), 'ok')
        self.assertEqual(swipe_result('forward1', [FORWARD], BOARD, TIMELINE), 'ok')
        self.assertEqual(swipe_result('back3', [BACK], BOARD, BOARD), 'ok')
        self.assertNotEqual(swipe_result('back3', [BACK], LIST, LIST), 'ok')
        self.assertNotEqual(swipe_result('back2', [BACK, BACK], TIMELINE, BOARD), 'ok')
        self.assertNotEqual(swipe_result('back1', [BACK], LIST, BOARD), 'ok')
        self.assertNotEqual(swipe_result('back1', [BACK], LIST, LIST), 'ok')
        self.assertNotEqual(swipe_result('back1', [FORWARD], LIST, TIMELINE), 'ok')

    def test_missing_delivery_and_content_only(self):
        self.assertEqual(swipe_result('back1', ['docket gesture: enabled +0ms'], LIST, LIST), 'none')
        self.assertEqual(swipe_result('back1', [SCROLL], LIST, LIST), 'scroll')
        self.assertEqual(swipe_result('cancel', [SCROLL], LIST, LIST), 'ok')
        self.assertNotEqual(swipe_result('off', [BACK], LIST, LIST), 'ok')
        self.assertNotEqual(swipe_result('graph', [SCROLL], GRAPH, BOARD), 'ok')

import unittest

from launch import retained


class Launch(unittest.TestCase):
    def test_reopen_needs_same_visible_frontmost_session(self):
        state = dict(pid=81, machine='Local', screen='Graph', tickets='Graph',
                     history_position=1, history_length=2)
        self.assertTrue(retained(state, state, 81, 1))
        for change in [dict(pid=82), dict(machine='other'), dict(tickets='List'),
                       dict(history_length=3), dict(selection='new')]:
            self.assertFalse(retained(state, dict(state, **change), 81, 1))
        for front, count in [(82, 1), (81, 0), (81, 2)]:
            self.assertFalse(retained(state, state, front, count))

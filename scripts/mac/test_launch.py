import unittest

from launch import background_pid, retained
from run import Failed


class Launch(unittest.TestCase):
    def test_focus_needs_another_app_in_front_and_one_visible_window(self):
        for observation, detail in [('81 1', 'front=docket visible=1'),
                                    ('82 0', 'front=other visible=0'),
                                    ('82 3', 'front=other visible=3'),
                                    ('-1 1', 'front=none visible=1'),
                                    ('81 2', 'front=docket visible=2'),
                                    ('gone', 'gone')]:
            with self.subTest(observation=observation):
                with self.assertRaises(Failed) as error:
                    background_pid(81, observation)
                self.assertEqual(str(error.exception), f'not-background {detail}')
        self.assertEqual(background_pid(81, '82 1'), 82)

    def test_reopen_needs_same_visible_frontmost_session(self):
        state = dict(pid=81, machine='Local', screen='Graph', tickets='Graph',
                     history_position=1, history_length=2)
        self.assertTrue(retained(state, state, 81, 1))
        for change in [dict(pid=82), dict(machine='other'), dict(tickets='List'),
                       dict(history_length=3), dict(selection='new')]:
            self.assertFalse(retained(state, dict(state, **change), 81, 1))
        for front, count in [(82, 1), (81, 0), (81, 2)]:
            self.assertFalse(retained(state, state, front, count))

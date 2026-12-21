import subprocess
import unittest

from unittest.mock import Mock, patch

from launch import background_pid, check_reuse, retained, sample_background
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

    @patch('launch.time.sleep')
    @patch('launch.time.monotonic', side_effect=[0, .02, .2, .4, .6, 3.01])
    def test_trace_does_not_retry_a_failed_first_read(self, clock, sleep):
        trace = []
        observe = Mock(side_effect=['81 1', '81 1', '82 1', '81 1', '81 0'])
        with self.assertRaisesRegex(Failed, '^not-background front=docket visible=1$'):
            sample_background(81, observe, trace)
        self.assertEqual(trace, ['+0.02s front=docket visible=1', '+0.40s front=other visible=1',
                                 '+0.60s front=docket visible=1', '+3.01s front=docket visible=0'])

    @patch('launch.time.sleep')
    @patch('launch.time.monotonic', side_effect=[0, .02, 3.01])
    def test_trace_keeps_original_background_pid(self, clock, sleep):
        trace = []
        self.assertEqual(sample_background(81, Mock(side_effect=['82 1', '83 1']), trace), 82)
        self.assertEqual(trace, ['+0.02s front=other visible=1', '+3.01s front=other-2 visible=1'])

    def test_changed_focus_after_machine_stops_before_reuse(self):
        for observation, detail in [('81 1', 'front=docket visible=1'),
                                    ('83 1', 'front=other visible=1'),
                                    ('82 0', 'front=other visible=0'),
                                    ('-1 1', 'front=none visible=1'),
                                    ('gone', 'gone')]:
            with self.subTest(observation=observation):
                ui = Mock(return_value=b'Choose the machine in the open docket window.')
                with self.assertRaises(Failed) as error:
                    check_reuse(81, 82, Mock(return_value=observation), ui)
                self.assertEqual(str(error.exception), f'focus-after-machine {detail}')
                ui.assert_called_once_with('--machine', 'other')

    def test_plain_reuse_reports_stdout_or_exit(self):
        for reply, detail in [(b'A docket window is already open.', 'A docket window is already open.'),
                              (b'x' * 81, 'x' * 80),
                              (subprocess.CalledProcessError(2, 'ui'), 'exit 2')]:
            with self.subTest(reply=reply):
                ui = Mock(side_effect=[b'Choose the machine in the open docket window.', reply])
                with self.assertRaises(Failed) as error:
                    check_reuse(81, 82, Mock(return_value='82 1'), ui)
                self.assertEqual(str(error.exception), f'reuse-output {detail}')
                ui.assert_called_with()

    def test_silent_reuse_passes_after_unchanged_observation(self):
        ui = Mock(side_effect=[b'Choose the machine in the open docket window.', b''])
        check_reuse(81, 82, Mock(return_value='82 1'), ui)
        ui.assert_called_with()

    def test_reopen_needs_same_visible_frontmost_session(self):
        state = dict(pid=81, machine='Local', screen='Graph', tickets='Graph',
                     history_position=1, history_length=2)
        self.assertTrue(retained(state, state, 81, 1))
        for change in [dict(pid=82), dict(machine='other'), dict(tickets='List'),
                       dict(history_length=3), dict(selection='new')]:
            self.assertFalse(retained(state, dict(state, **change), 81, 1))
        for front, count in [(82, 1), (81, 0), (81, 2)]:
            self.assertFalse(retained(state, state, front, count))

"""Checks for the machine-wide gate slots."""
from pathlib import Path
import os
import select
import signal
import subprocess
import sys
import tempfile
import threading
import unittest

import gate_slot

SCRIPT = Path(__file__).resolve().parent / "gate_slot.py"


class SlotCount(unittest.TestCase):
    def test_sized_to_the_machine(self):
        self.assertEqual(gate_slot.slot_count(16), 3)
        self.assertEqual(gate_slot.slot_count(8), 1)
        self.assertEqual(gate_slot.slot_count(2), 1)

    def test_override(self):
        self.assertEqual(gate_slot.slot_count(16, "1"), 1)
        self.assertEqual(gate_slot.slot_count(4, "5"), 5)
        with self.assertRaises(ValueError):
            gate_slot.slot_count(16, "0")

    def test_extra_slots_need_headroom(self):
        self.assertTrue(gate_slot.usable(0, 99.0, 16))
        self.assertTrue(gate_slot.usable(2, 15.9, 16))
        self.assertFalse(gate_slot.usable(1, 16.0, 16))


class Acquire(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.folder = Path(temp.name)
        self.lines = []

    def take(self, slots=2, load=0.0, cpus=16):
        return gate_slot.acquire(self.folder, slots, cpus, poll=0.01,
                                 load=lambda: (load, 0, 0), say=self.lines.append)

    def test_second_gate_takes_the_next_slot(self):
        first, first_lock = self.take()
        second, second_lock = self.take()
        self.assertEqual((first, second), (0, 1))
        first_lock.close()
        second_lock.close()

    def test_busy_machine_waits_for_slot_zero_held_by_older_gate(self):
        _, held = gate_slot.try_slots(self.folder, 2, 40.0, 16)
        threading.Timer(0.2, held.close).start()
        slot, lock = self.take(load=40.0)
        self.assertEqual(slot, 0)
        self.assertIn("gate: waiting for one of 2 gate slots (queue position 1)", self.lines)
        lock.close()


class Command(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.folder = temp.name
        self.env = dict(os.environ, DOCKET_GATE_LOCK_DIR=self.folder, DOCKET_GATE_SLOTS="1")

    def start(self, *command, slots=1, headroom=None):
        launcher = [str(SCRIPT)]
        if headroom is not None:
            launcher = ["-c", """
import os
import runpy
import sys

marker, script = sys.argv[1:3]
os.getloadavg = lambda: (0 if os.path.exists(marker) else os.cpu_count() or 1, 0, 0)
sys.argv = sys.argv[2:]
runpy.run_path(script, run_name="__main__")
""", str(headroom), str(SCRIPT)]
        process = subprocess.Popen([sys.executable, *launcher, "--", *command],
                                   env=dict(self.env, DOCKET_GATE_SLOTS=str(slots)),
                                   stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                   stderr=subprocess.PIPE, bufsize=0)
        self.addCleanup(self.finish, process)
        return process

    @staticmethod
    def finish(process):
        process.stdin.close()
        if process.poll() is None:
            process.kill()
        process.wait(timeout=10)
        process.stdout.close()
        process.stderr.close()

    def line(self, stream):
        ready, _, _ = select.select([stream], [], [], 10)
        self.assertTrue(ready, "gate didn't print its next line")
        return stream.readline().decode().strip()

    def test_waiters_run_in_arrival_order(self):
        holder = self.start("sh", "-c", "echo ready; read _")
        self.assertEqual(self.line(holder.stdout), "ready")
        order = Path(self.folder) / "order"
        waiters = []
        for place, name in enumerate(("first", "second", "third"), start=1):
            waiter = self.start("sh", "-c", 'echo "$1" >> "$2"', "sh", name, str(order))
            self.assert_place(waiter, place)
            waiters.append(waiter)
            if name != "third":
                waiter.send_signal(signal.SIGSTOP)
                _, status = os.waitpid(waiter.pid, os.WUNTRACED)
                self.assertTrue(os.WIFSTOPPED(status))

        holder.stdin.close()
        holder.wait(timeout=10)
        # Let the tail poll for the free slot before either older waiter can poll.
        with self.assertRaises(subprocess.TimeoutExpired, msg="third waiter took the free slot"):
            waiters[2].wait(timeout=3)
        self.assertFalse(select.select([waiters[2].stderr], [], [], 0)[0], "place did not change")
        for waiter in waiters[:2]:
            waiter.send_signal(signal.SIGCONT)
        for waiter in waiters:
            self.assertEqual(waiter.wait(timeout=10), 0)
        self.assertEqual(order.read_text().splitlines(), ["first", "second", "third"])

    def test_killed_waiters_stop_counting_toward_place(self):
        holder = self.start("sh", "-c", "echo ready; read _")
        self.assertEqual(self.line(holder.stdout), "ready")
        first, second, third = (self.start_queued(place) for place in (1, 2, 3))
        second.kill()
        self.assertEqual(second.wait(timeout=10), -signal.SIGKILL)
        self.assert_place(third, 2)
        first.kill()
        self.assertEqual(first.wait(timeout=10), -signal.SIGKILL)
        self.assert_place(third, 1)
        holder.stdin.close()
        holder.wait(timeout=10)
        self.assertEqual(third.wait(timeout=10), 0)
        self.assertRegex(
            third.stderr.read().decode(),
            r"\Agate: slot 1 of 1 after \d+s wait\n"
            r"gate: total \d+s \(including slot wait\)\n\Z",
        )

    def start_queued(self, place):
        waiter = self.start("true")
        self.assert_place(waiter, place)
        return waiter

    def assert_place(self, waiter, place, slots=1):
        self.assertEqual(self.line(waiter.stderr),
                         f"gate: waiting for one of {slots} gate slots (queue position {place})")

    def test_killed_running_gate_releases_its_slot(self):
        holder = self.start("sh", "-c", "echo ready; read _")
        self.assertEqual(self.line(holder.stdout), "ready")
        waiter = self.start_queued(1)
        holder.kill()
        self.assertEqual(holder.wait(timeout=10), -signal.SIGKILL)
        self.assertEqual(waiter.wait(timeout=10), 0)

    def test_head_takes_the_higher_slot_when_load_drops(self):
        headroom = Path(self.folder) / "headroom"

        def start_gate():
            return self.start("sh", "-c", 'echo "$DOCKET_GATE_SLOT"; read _',
                              slots=2, headroom=headroom)

        holder = start_gate()
        self.assertEqual(self.line(holder.stdout), "0")
        head = start_gate()
        self.assert_place(head, 1, slots=2)
        tail = start_gate()
        self.assert_place(tail, 2, slots=2)
        headroom.touch()
        self.assertEqual(self.line(head.stdout), "1")
        self.assert_place(tail, 1, slots=2)
        head.stdin.close()
        head.wait(timeout=10)
        self.assertEqual(self.line(tail.stdout), "1")

    def test_runs_the_command_with_its_slot_and_exit_code(self):
        done = subprocess.run([sys.executable, str(SCRIPT), "--", "sh", "-c", "echo $DOCKET_GATE_SLOT; exit 3"],
                              env=self.env, capture_output=True, text=True, check=False)
        self.assertEqual((done.returncode, done.stdout), (3, "0\n"))
        self.assertIn("gate: slot 1 of 1", done.stderr)

    def test_refuses_without_a_command(self):
        done = subprocess.run([sys.executable, str(SCRIPT)], env=self.env, capture_output=True, check=False)
        self.assertEqual(done.returncode, 2)

    def test_one_slot_runs_gates_one_at_a_time(self):
        first = self.start("sh", "-c", "echo $$; read _")
        child = int(self.line(first.stdout))
        second = self.start_queued(1)
        first.send_signal(signal.SIGTERM)
        self.assertEqual(first.wait(timeout=10), 128 + signal.SIGTERM)
        with self.assertRaises(ProcessLookupError):
            os.kill(child, 0)  # the signal reached the gate itself, not only the slot holder
        self.assertEqual(second.wait(timeout=10), 0)


if __name__ == "__main__":
    unittest.main()

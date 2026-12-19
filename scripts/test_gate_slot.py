"""Checks for the machine-wide gate slots."""
from pathlib import Path
import os
import signal
import subprocess
import sys
import tempfile
import threading
import time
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

    def test_busy_machine_waits_for_slot_zero(self):
        _, held = self.take()
        threading.Timer(0.2, held.close).start()
        slot, lock = self.take(load=40.0)
        self.assertEqual(slot, 0)
        self.assertIn("gate: waiting for one of 2 gate slots", self.lines)
        lock.close()


class Command(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.folder = temp.name
        self.env = dict(os.environ, DOCKET_GATE_LOCK_DIR=self.folder, DOCKET_GATE_SLOTS="1")

    def start(self, *command):
        return subprocess.Popen([sys.executable, str(SCRIPT), "--", *command], env=self.env,
                                stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)

    def test_runs_the_command_with_its_slot_and_exit_code(self):
        done = subprocess.run([sys.executable, str(SCRIPT), "--", "sh", "-c", "echo $DOCKET_GATE_SLOT; exit 3"],
                              env=self.env, capture_output=True, text=True, check=False)
        self.assertEqual((done.returncode, done.stdout), (3, "0\n"))
        self.assertIn("gate: slot 1 of 1", done.stderr)

    def test_refuses_without_a_command(self):
        done = subprocess.run([sys.executable, str(SCRIPT)], env=self.env, capture_output=True, check=False)
        self.assertEqual(done.returncode, 2)

    def test_one_slot_runs_gates_one_at_a_time(self):
        first = self.start("sh", "-c", "echo $$; exec sleep 30")
        child = int(first.stdout.readline())
        self.wait_for_lock()
        second = self.start("true")
        time.sleep(0.5)
        self.assertIsNone(second.poll())
        first.send_signal(signal.SIGTERM)
        self.assertEqual(first.wait(timeout=10), 128 + signal.SIGTERM)
        with self.assertRaises(ProcessLookupError):
            os.kill(child, 0)  # the signal reached the gate itself, not only the slot holder
        self.assertEqual(second.wait(timeout=10), 0)
        self.assertIn("waiting for one of 1 gate slots", second.stderr.read())
        first.stdout.close()
        first.stderr.close()
        second.stdout.close()
        second.stderr.close()

    def wait_for_lock(self):
        lock = Path(self.folder) / "slot-0.lock"
        for _ in range(500):
            if lock.exists():
                probe = subprocess.run(["flock", "-n", str(lock), "true"], check=False)
                if probe.returncode:
                    return
            time.sleep(0.01)
        self.fail("first gate never took its slot")


if __name__ == "__main__":
    unittest.main()

#!/usr/bin/env python3
"""Run a command while holding one of a few machine-wide gate slots.

Builds from many checkouts gate on one machine. Each gate already limits itself
(nice, CARGO_BUILD_JOBS, RUST_TEST_THREADS); the slots cap how many run at once.
Slot 0 is always usable. Higher slots are taken only while the one-minute load
average is below the CPU count, so extra gates never pile onto a busy machine.
Gates sharing a lock folder take slots in queue order.

Usage: python3 scripts/gate_slot.py -- COMMAND [ARGS...]
Environment: DOCKET_GATE_SLOTS overrides the slot count, DOCKET_GATE_LOCK_DIR the
lock folder. The command runs with DOCKET_GATE_SLOT set to the slot it holds.
HOUSE_GATE_ADMISSION_FD is an optional inherited fd (above stderr). It carries
one waiting, progress <line>, or acquired message per line. If writing fails,
only the human-readable progress goes to stderr. The check does not inherit
this fd or the variable.
"""
import fcntl
import os
import signal
import subprocess
import sys
import time
from pathlib import Path

POLL_SECONDS = 2
CPUS_PER_GATE = 5


def slot_count(cpus, override=None):
    """Gates use about three cores each; leave the rest for the builds themselves."""
    if override:
        count = int(override)
        if count < 1:
            raise ValueError("DOCKET_GATE_SLOTS must be at least 1")
        return count
    return max(1, cpus // CPUS_PER_GATE)


def usable(slot, load, cpus):
    return slot == 0 or load < cpus


def lock_dir(override=None):
    return Path(override) if override else Path("/tmp") / f"docket-gate-{os.getuid()}"


def try_slots(folder, slots, load, cpus):
    """Return (slot, open lock file) for the first free usable slot, else None."""
    for slot in range(slots):
        if not usable(slot, load, cpus):
            continue
        handle = (folder / f"slot-{slot}.lock").open("a")
        try:
            fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            handle.close()
            continue
        return slot, handle
    return None


def waiter_number(path):
    return int(path.stem.removeprefix("waiter-"))


def queued_paths(folder):
    return sorted(folder.glob("waiter-*.lock"), key=waiter_number)


def queue_place(folder, own):
    """Count locked entries before ours, discarding entries left by dead waiters."""
    place = 1
    for path in queued_paths(folder):
        if path == own:
            break
        with path.open("a") as entry:
            try:
                fcntl.flock(entry, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError:
                place += 1
            else:
                path.unlink()
    return place


def acquire(folder, slots, cpus, *, poll=POLL_SECONDS, load=os.getloadavg, say=print):
    folder.mkdir(mode=0o700, parents=True, exist_ok=True)
    start = time.monotonic()
    previous_place = None
    # The mutex serializes registration and admission; it is never held while
    # sleeping or running a gate. Only a waiter's own open file keeps its place.
    with (folder / "queue.lock").open("a") as mutex:
        fcntl.flock(mutex, fcntl.LOCK_EX)
        queued = queued_paths(folder)
        number = waiter_number(queued[-1]) + 1 if queued else 1
        own = folder / f"waiter-{number}.lock"
        with own.open("a") as entry:
            fcntl.flock(entry, fcntl.LOCK_EX)
            while True:
                place = queue_place(folder, own)
                held = try_slots(folder, slots, load()[0], cpus) if place == 1 else None
                if held:
                    own.unlink()
                fcntl.flock(mutex, fcntl.LOCK_UN)
                if held:
                    waited = time.monotonic() - start
                    say(f"gate: slot {held[0] + 1} of {slots} after {waited:.0f}s wait")
                    return held
                if place != previous_place:
                    say(f"gate: waiting for one of {slots} gate slots (queue position {place})")
                    previous_place = place
                time.sleep(poll)
                fcntl.flock(mutex, fcntl.LOCK_EX)


def run(command, slot):
    child = subprocess.Popen(command, env=dict(os.environ, DOCKET_GATE_SLOT=str(slot)))

    def forward(signum, _frame):
        child.send_signal(signum)

    for signum in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
        signal.signal(signum, forward)
    return child.wait()


def main(argv):
    if not argv or argv[0] != "--" or len(argv) < 2:
        print("usage: gate_slot.py -- COMMAND [ARGS...]", file=sys.stderr)
        return 2
    cpus = os.cpu_count() or 1
    try:
        slots = slot_count(cpus, os.environ.get("DOCKET_GATE_SLOTS"))
    except ValueError as error:
        print(f"gate: {error}", file=sys.stderr)
        return 2
    try:
        admission_fd = int(os.environ.pop("HOUSE_GATE_ADMISSION_FD", "-1"))
    except ValueError:
        admission_fd = -1

    def report(event, line=None):
        nonlocal admission_fd
        if admission_fd > 2:
            message = event if line is None else f"{event} {line}"
            data = f"{message}\n".encode()
            try:
                if os.write(admission_fd, data) == len(data):
                    return
            except (OSError, OverflowError):
                pass
            admission_fd = -1
        if line is not None:
            print(line, file=sys.stderr, flush=True)

    start = time.monotonic()
    report("waiting")
    slot, handle = acquire(lock_dir(os.environ.get("DOCKET_GATE_LOCK_DIR")), slots, cpus,
                           say=lambda line: report("progress", line))
    with handle:
        report("acquired")
        code = run(argv[1:], slot)
    print(f"gate: total {time.monotonic() - start:.0f}s (including slot wait)",
          file=sys.stderr, flush=True)
    return 128 - code if code < 0 else code


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

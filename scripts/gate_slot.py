#!/usr/bin/env python3
"""Run a command while holding one of a few machine-wide gate slots.

Builds from many checkouts gate on one machine. Each gate already limits itself
(nice, CARGO_BUILD_JOBS, RUST_TEST_THREADS); the slots cap how many run at once.
Slot 0 is always usable. Higher slots need idle CPU time and memory headroom.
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
NANOSECONDS = 1_000_000_000
CPUS_PER_DEFAULT_SLOT = 5
DEFAULT_MAX_SLOTS = 3
# Standard gate runs set CARGO_BUILD_JOBS and RUST_TEST_THREADS to three.
GATE_CPU_RESERVE = 3
SPARE_CPU_CORES = 1
MEMORY_STALL_PERCENT = 1.0
MIN_MEMORY_AVAILABLE_PERCENT = 10
PROC = Path("/proc")


def slot_count(cpus, override=None):
    """Gates use about three cores each; leave the rest for the builds themselves."""
    if override:
        count = int(override)
        if count < 1:
            raise ValueError("DOCKET_GATE_SLOTS must be at least 1")
        return count
    return min(DEFAULT_MAX_SLOTS, max(1, cpus // CPUS_PER_DEFAULT_SLOT))


def usable(slot, load, cpus, *, idle=None, memory_ok=True, recent=0):
    if slot == 0:
        return True
    if idle is None:
        return load < cpus
    return memory_ok and idle >= GATE_CPU_RESERVE * (1 + recent) + SPARE_CPU_CORES


def read_proc(path):
    try:
        return path.read_text()
    except OSError:
        return None


def cpu_times(stat):
    try:
        fields = stat.splitlines()[0].split() if stat else []
        # Guest time is already included in user and nice. Only idle is spare.
        ticks = tuple(map(int, fields[1:9]))
        if fields[0] == "cpu" and len(ticks) == 8:
            return ticks
    except (IndexError, ValueError):
        pass
    return None


def idle_cores(before, after, cpus):
    if before is None or after is None:
        return 0.0
    elapsed = tuple(end - start for start, end in zip(before, after))
    total = sum(elapsed)
    if min(elapsed) < 0 or total == 0:
        return 0.0
    return cpus * elapsed[3] / total


def memory_headroom(psi, meminfo):
    """Use recent task stalls, or available RAM on kernels without memory PSI."""
    try:
        if psi is not None:
            for line in psi.splitlines():
                kind, *fields = line.split()
                if kind == "some":
                    averages = dict(field.split("=", 1) for field in fields)
                    return 0 <= float(averages["avg10"]) < MEMORY_STALL_PERCENT
            return False
        memory = dict(line.split(":", 1) for line in (meminfo or "").splitlines())
        total = int(memory["MemTotal"].split()[0])
        available = int(memory["MemAvailable"].split()[0])
        return total > 0 and available * 100 >= total * MIN_MEMORY_AVAILABLE_PERCENT
    except (IndexError, KeyError, ValueError):
        return False


def lock_dir(override=None):
    return Path(override) if override else Path("/tmp") / f"docket-gate-{os.getuid()}"


def try_slot(folder, slot):
    """Return a held slot and its open lock file, or None if occupied."""
    handle = (folder / f"slot-{slot}.lock").open("a")
    try:
        fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        handle.close()
        return None
    return slot, handle


def recent_slots(folder, since_ns):
    """Count held lanes whose CPU use may not yet be in the sample, under queue.lock."""
    count = 0
    for path in folder.glob("slot-*.lock"):
        with path.open("r") as handle:
            if os.fstat(handle.fileno()).st_mtime_ns < since_ns:
                continue
            try:
                fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError:
                count += 1
    return count


def measured_headroom(folder, proc, cpus, previous, poll_ns):
    before, before_ns = previous
    now_ns = time.time_ns()
    after = cpu_times(read_proc(proc / "stat"))
    recent_sample = 0 < now_ns - before_ns <= 3 * poll_ns
    idle = idle_cores(before, after, cpus) if recent_sample else 0.0
    if not usable(1, None, cpus, idle=idle):
        return False, (after, now_ns)

    psi = read_proc(proc / "pressure/memory")
    memory_ok = memory_headroom(psi, read_proc(proc / "meminfo") if psi is None else None)
    # A gate started during the window or one poll before it may not be busy yet.
    recent = recent_slots(folder, before_ns - poll_ns)
    return usable(1, None, cpus, idle=idle, memory_ok=memory_ok, recent=recent), (after, now_ns)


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
    previous_sample = (None, 0)
    poll_ns = int(poll * NANOSECONDS)
    proc = PROC if (PROC / "stat").is_file() else None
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
                held = try_slot(folder, 0) if place == 1 else None
                if place == 1 and not held and slots > 1:
                    if proc is None:
                        extra = usable(1, load()[0], cpus)
                    else:
                        extra, previous_sample = measured_headroom(
                            folder, proc, cpus, previous_sample, poll_ns)
                    if extra:
                        for slot in range(1, slots):
                            held = try_slot(folder, slot)
                            if held:
                                break
                if held:
                    if proc is not None:
                        os.utime(held[1].fileno(), None)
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

"""Run inside the disposable namespace created by prove-phone-owner.sh."""

import errno
import json
import os
from pathlib import Path
import resource
import socket
import subprocess
import sys

BIN = Path("/opt/docket-phone/bin")
HC = BIN / "herdr-core"
PROBE = BIN / "docket"
OWNER = Path("/var/lib/docket-phone/owner")
AGENT = Path("/tmp/agent")
PROJECT = OWNER / "projects/fixture"
COMMON = PROJECT / ".git"
RECORD = COMMON / "docket/record"
CREDENTIAL = OWNER / "fixture-credential"
OWNER_SOCKET = OWNER / "run/herdr-core/phone.sock"
PUBLIC = Path("/tmp/public")
OWNER_UID = 1001
AGENT_UID = 1002


def command(home, uid, *args):
    session = "phone" if home == OWNER else "agent"
    return [
        "setpriv", "--reuid", str(uid), "--regid", str(uid), "--clear-groups",
        "--no-new-privs", "--inh-caps=-all", "--ambient-caps=-all", "--bounding-set=-all",
        "env", "-i", f"HOME={home}", "PATH=/usr/bin", "SHELL=/bin/sh",
        f"XDG_CONFIG_HOME={home}/config", f"XDG_STATE_HOME={home}/state",
        f"XDG_DATA_HOME={home}/data", f"XDG_CACHE_HOME={home}/cache",
        f"HC_SESSION={session}",
        f"HC_SOCKET={home}/run/herdr-core/{session}.sock", *map(str, args),
    ]


def hc(home, uid, *args):
    return subprocess.check_output(command(home, uid, HC, *args), text=True, timeout=15)


def run_and_wait(home, uid, name, *args):
    hc(home, uid, "run", "--bg", "--name", name, "--label", "ticket=docket-1ph.2",
       "--label", "scratch=1", "--no-notify", "--cwd", home, *args)
    result = json.loads(hc(home, uid, "wait", name))
    screen = hc(home, uid, "read", "--lines", "30", name)
    assert result.get("exit_code") == 0, (result, screen)
    return screen


def denied(action):
    try:
        action()
    except OSError as err:
        assert err.errno == errno.EACCES, err
    else:
        raise AssertionError("OS allowed protected access")


def agent_terminal():
    assert os.getuid() == AGENT_UID
    with socket.socket(socket.AF_UNIX) as client:
        # Attach and input share this endpoint; no API request can reach the core.
        denied(lambda: client.connect(str(OWNER_SOCKET)))
    denied(lambda: RECORD.write_text("non-owner wrote\n"))
    denied(CREDENTIAL.read_text)
    denied(lambda: PROBE.open("r+b"))
    assert PUBLIC.read_text() == "readable fixture\n"
    result = subprocess.check_output([PROBE], text=True, timeout=3)
    assert "NOT PROVED: the dedicated owner account is not established" in result, result
    print(f"agent uid={os.getuid()}: owner core, operation, record, credential and code denied; public read allowed")


def setup():
    # Refuse direct invocation, especially if run as host root by mistake.
    mapping = Path("/proc/self/uid_map").read_text().splitlines()
    if (sys.argv[1:] != ["--scratch-bootstrap"] or __file__ != "/proof.py"
            or os.getuid() != 0 or len(mapping) != 2 or mapping[0].split()[1] == "0"
            or Path("/home").exists()):
        raise SystemExit("Run via prove-phone-owner.sh in a rootless namespace.")
    for limit, value in [(resource.RLIMIT_CPU, 40), (resource.RLIMIT_AS, 1024**3),
                         (resource.RLIMIT_NPROC, 64), (resource.RLIMIT_FSIZE, 8 * 1024**2),
                         (resource.RLIMIT_CORE, 0)]:
        resource.setrlimit(limit, (value, value))
    Path("/etc/passwd").write_text(
        f"root:x:0:0:scratch root:/tmp:/bin/sh\n"
        f"owner:x:{OWNER_UID}:{OWNER_UID}:scratch owner:{OWNER}:/bin/sh\n"
        f"agent:x:{AGENT_UID}:{AGENT_UID}:scratch agent:{AGENT}:/bin/sh\n"
    )
    for home, uid in [(OWNER, OWNER_UID), (AGENT, AGENT_UID)]:
        home.mkdir(parents=True, mode=0o700)
        os.chown(home, uid, uid)
        (home / "run").mkdir(mode=0o700)
        os.chown(home / "run", uid, uid)
    (COMMON / "docket").mkdir(parents=True)
    for path in (OWNER / "projects", PROJECT, COMMON, COMMON / "docket"):
        os.chown(path, OWNER_UID, OWNER_UID)
    RECORD.write_text("original fixture\n")
    CREDENTIAL.write_text("dummy credential\n")
    for path in (RECORD, CREDENTIAL):
        os.chown(path, OWNER_UID, OWNER_UID)
    PUBLIC.write_text("readable fixture\n")
    print(f"kernel UID map:\n{Path('/proc/self/uid_map').read_text().rstrip()}", flush=True)


def proof():
    setup()
    unproved = subprocess.check_output(command(OWNER, OWNER_UID, PROBE), text=True, timeout=3)
    assert "NOT PROVED: not running directly" in unproved, unproved
    print(f"owner uid={OWNER_UID} outside Herdr: {unproved.strip()}", flush=True)
    hc(OWNER, OWNER_UID, "run", "--bg", "--name", "fixture-writer", "--label", "ticket=docket-1ph.2",
       "--label", "scratch=1", "--no-notify", "--cwd", OWNER, PROBE)
    report = run_and_wait(AGENT, AGENT_UID, "fixture-agent", "/usr/bin/python3", __file__, "--agent")
    assert f"agent uid={AGENT_UID}: owner core" in report, report
    print(report.strip(), flush=True)
    assert RECORD.read_text() == "original fixture\n"
    ready = hc(OWNER, OWNER_UID, "read", "--lines", "30", "fixture-writer")
    assert "PROVED: ready" in ready, ready

    def alternate(*args):
        return subprocess.check_output(
            command(OWNER, OWNER_UID, "env", "HC_SESSION=alternate",
                    f"HC_SOCKET={OWNER}/run/herdr-core/alternate.sock", HC, *args), text=True, timeout=15)
    alternate("run", "--bg", "--name", "wrong-core", "--label", "ticket=docket-1ph.2",
              "--label", "scratch=1", "--no-notify", "--cwd", OWNER, PROBE)
    stopped = json.loads(alternate("wait", "wrong-core", "--timeout", "2"))
    alternate_screen = alternate("read", "--lines", "30", "wrong-core")
    assert stopped.get("exit_code") == 0 and "NOT PROVED: not running directly" in alternate_screen, (stopped, alternate_screen)
    print("a different core under the same owner UID could not prove its terminal belongs to the enrolled core", flush=True)
    hc(OWNER, OWNER_UID, "keys", "fixture-writer", "f", "i", "x", "t", "u", "r", "e", "enter")
    result = json.loads(hc(OWNER, OWNER_UID, "wait", "fixture-writer"))
    assert result.get("exit_code") == 0, result
    output = hc(OWNER, OWNER_UID, "read", "--lines", "30", "fixture-writer")
    assert "PROVED: ready" in output and "FIXTURE SAVED" in output, output
    assert RECORD.read_text() == "written by owner\n"
    print(f"owner uid={OWNER_UID} in private Herdr: positive input and persisted fixture verified", flush=True)

    outside = run_and_wait(OWNER, OWNER_UID, "outside-store", PROBE, "/tmp")
    assert "NOT PROVED: the checkout or Git common directory" in outside, outside
    (PROJECT / "linked").symlink_to(COMMON, target_is_directory=True)
    linked = run_and_wait(OWNER, OWNER_UID, "linked-store", PROBE, PROJECT / "linked")
    assert "NOT PROVED: the checkout or Git common directory" in linked, linked
    (COMMON / "docket").chmod(0o777)
    shared_store = run_and_wait(OWNER, OWNER_UID, "shared-store", PROBE)
    assert "NOT PROVED: the checkout or Git common directory" in shared_store, shared_store
    (COMMON / "docket").chmod(0o755)
    OWNER_SOCKET.parent.chmod(0o777)
    shared_socket = run_and_wait(OWNER, OWNER_UID, "shared-socket", PROBE)
    assert "NOT PROVED: the dedicated owner's private Herdr endpoint" in shared_socket, shared_socket
    print("owner core refused outside, symlinked and shared stores, and a writable socket directory", flush=True)


if __name__ == "__main__":
    if sys.argv[1:] == ["--agent"]:
        agent_terminal()
    else:
        proof()

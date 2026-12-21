## Summary

Tickets: docket-1ph.2
Design: None: nothing a user sees changes.

The security boundary for phone writes (phone inbox spec, decision 2): a check docket will run before showing a phone write and again before saving it, plus a written proposal for the owner-only account it expects. Phone writes stay off; nothing on any machine was set up.

```text
docket-platform::owner_boundary::check(checkout, common_dir) -> Verdict
  Linux: Proved only if all hold
    enrolled private owner UID and record store on a protected path
    trusted installed docket and herdr-core executables
    direct same-UID Herdr parent, foreground PTY
    private Herdr socket whose kernel-reported peer is the expected core
    that core reports this docket PID as a live terminal's main program
  anything missing, unreadable or unsupported -> NotProved(reason)
  other platforms -> Unsupported
never counts: terminal label or address, process name, SSH environment, --owner, agent hook cues
```

[Proposal for the owner account](builds/docket-1ph.2/plan.md): what would change, setup only after you agree, what the check verifies and what it can't, and how to undo it.

## Evidence

Scratch proof with rootless user, mount, PID and network namespaces: subordinate UIDs, no root, made-up data, real Herdr Core 0.1.23 sockets and kernel credentials.

- **Agent account (UID 1002):** the kernel refused its connection to the owner socket, its writes to the record and code, and its read of a dummy credential; the check refused the owner operation and the record was unchanged.
- **Owner account outside its core, or in a second core:** not proved.
- **Owner account in the enrolled core:** proved; owner input reached the probe and the scratch record changed. The same core refused an outside store, a symlinked store, and writable store or socket directories.
- **Before:** the wrong-core test reached `PROVED` when the check looked only at the Herdr executable and socket. **After:** the core must report the calling PID as its terminal's program, and that test refuses. Each never-counts cue has a fresh-process test that it alone can't pass the check.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 436d4ebc on base 40833877.
- **Not verified:** the phone over SSH, a real protected record store, and the desktop and coordinator workflows on a split setup. The check can't tell whether someone else holds your device or credentials, or whether an administrator gave agents the owner account.

## Merge Danger

**Door:** two-way

**Blast Radius:** none-live

A new check with no caller yet, a scratch proof script and a proposal; no write path uses it until the phone write tickets.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

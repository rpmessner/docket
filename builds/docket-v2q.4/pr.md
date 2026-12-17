## Summary

Tickets: docket-v2q.4

Design: Specified: the owner described the look

On my_mac the desktop's tab said Herdr was offline and showed no coordinator buttons, though Herdr was running. The far docket runs over a non-login ssh shell, where `~/.local/bin` (Herdr's `hc`) isn't on PATH. docket now finds `hc` where Herdr installs it, using the lookup pull request 296 added for macOS, on Linux too.

```text
find hc     PATH only                 ->  PATH, then ~/.local/bin, Homebrew and /usr/local/bin
no hc       read as "Herdr offline"   ->  "Herdr's hc not found at ~/.local/bin/hc or on PATH"; retried, never Offline
far footer  no buttons                ->  Focus / Start / Resume, as in the desktop's own window
```

Visual change: docket-v2q.4/coordinator-658: far footer at 658 px shows Focus for the live coordinator instead of nothing
Visual change: docket-v2q.4/coordinator-1198: far footer at 1198 px shows Focus for the live coordinator instead of nothing

## Evidence

Captured: 1f3b796e262759a8baf5c5fbc0f505fea23f9df2 c64860b1bd61ced97314666fb496ba961aa000f4

- On the desktop, `env -i HOME=$HOME PATH=/usr/bin:/bin docket coordinator --json` reported global offline before; with this build it lists t1dx, t16s and the other live coordinators.
- A scratch-HOME test failed before the change (null instead of the fake's address) and passes for a fake `hc` in `~/.local/bin`, a failing `hc`, and no `hc` at all.
- Captures use made-up machines and projects; the extras show the not-found state and Local.
- `scripts/gate.sh` exited 0.
- Not verified: on my_mac against the real desktop; the check is pressing Focus on the desktop's tab there.

## Merge Danger

**Door:** two-way

**Blast Radius:** coordinator lookup

🤖 Generated with [Claude Code](https://claude.com/claude-code)

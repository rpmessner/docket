## Summary

Tickets: docket-8o4

On 2026-12-18 a docket-window test held the shared gate lock for 11 hours. Four builds queued behind it, and `docket stalled` called them all "building". Docket now sees a build's process tree on Linux and flags a build stuck on the gate.

```text
live_snapshot (once per read)
  gate_locks::inspect(build terminal pids)      Linux: /proc/locks + /proc/<pid>; elsewhere: nothing
    blocked_on_lock  a descendant flock waits    -> since the flock started
    running_gate     a descendant holds it, or gate.sh / closeout.py gate runs -> since the command started
stalled
  under 45 minutes -> Building (unchanged)
  over 45 minutes  -> GateStalled { terminal, stall, elapsed, holder { pid, command, worktree } }
                      needs_attention, board "work", window stalled chip and Stuck row
```

- Docket only reads; it never kills or releases a lock.
- With no Herdr, no lock file or no `/proc` (macOS), it behaves as before.
- A gate-stalled build keeps its capacity slot and is never re-dispatched; dependants show as waiting on a stalled blocker.

For the other half of docket-8o4 (unparking wakes the coordinator, in the skills repo): `docket stalled --json` already gives `board` and `needs_attention`, and gate stalls appear there as `kind: "gate_stalled"` with the holder.

## Evidence

- Reproduced first: a scratch repo, a lock held by `flock gate.lock sleep 30` and a waiting `flock` behind a mock live terminal. Before the fix, `docket stalled --json` said `building`, with empty `needs_attention`.
- Red then green at each seam: the platform lock reader (11 tests, including a real Linux flock waiter and holder), core stalled rules (at the limit stays Building, past it GateStalled with the holder), the CLI board (19 integration tests, including a fresh waiter staying building and running with no lock file) and the window's stalled chip and Stuck row.
- Full gate recorded with closeout at the head (4m19s); the platform boundary test keeps `/proc` code inside docket-platform.

## Merge Danger

**Door:** two-way

**Blast Radius:** stalled

Adds a /proc read to every live snapshot on Linux. If it misreads, the worst case is a false "stuck on gate" after 45 minutes; it changes no state.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

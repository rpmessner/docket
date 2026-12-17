## Summary

Tickets: docket-8i6.3

Design: None: nothing a user sees changes.

A notice that no coordinator can receive is no longer lost. It is kept, shown as waiting, survives a window restart, and is delivered once to the coordinator routing picks when one is reachable.

```text
notice (ready, decision, triage, removed Go, proposal, pull)
  no reachable coordinator
    -> typed receipt in <git common dir>/docket/notices.json   (lock + atomic replace; no addresses, no paste text)
    -> the existing coordinator warning shows waiting work
  a coordinator becomes reachable (or the window restarts)
    -> recheck the subject now: still ready, not claimed, still applies?
         no  -> dropped, receipt says why ("ticket already claimed")
         yes -> resolve today's destination (pull request 281), reserve, paste once
  reservation written but no confirmation (crash) -> uncertain, never resent elsewhere
```

## Evidence

- Before: `offline_restart` recorded zero sends when the coordinator came up before the window reopened, and `offline_decisions` kept no waiting receipt; reopening offline again after delivery pasted twice.
- After: exactly one ready paste across both restarts; `offline_claim` drops a notice whose ticket was claimed meanwhile, with the reason; `offline_decisions` splits two pending decisions between two coordinators; an unrelated success no longer clears an uncertain receipt.
- `scripts/gate.sh` exited 0 (1,021 Rust tests).

## Merge Danger

**Door:** two-way

**Blast Radius:** wakes

The store is local to the checkout (shared by its worktrees, untracked). A crash between reservation and paste leaves the notice uncertain rather than risking a duplicate; that was not tried with a real process kill.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

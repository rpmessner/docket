## Summary

Tickets: docket-8i6.2

Design: None: nothing a user sees changes.

Second slice of one coordinator per initiative (spec `docs/specs/epic-coordinators.md`, decisions 10, 11, 19, 22). Each notice about a ticket now goes to the coordinator of the ticket's initiative, using the scopes from pull request 276.

| Notice | Goes to |
| --- | --- |
| ready, needs your decision, answered fallback, step done | the initiative's coordinator, else repo, else global |
| Approved | repo coordinator (it merges); the initiative's copy is information only |
| Sent back, advisory check failed | the initiative's coordinator, else repo |
| Merged | the initiative's coordinator, never the repo coordinator that merged; if the initiative's coordinator is gone, nothing is sent and the repo coordinator retires it |
| a ticket moved to another initiative | later notices follow the move; a build already running stays with the coordinator that launched it (verified hold or build loop and live terminal) |
| an answer whose asker is still running | straight to the asker, as today |

A ready batch is split by destination. An uncertain paste is never re-sent to a fallback. Repos with no scoped coordinator behave exactly as before, including the existing merge notice.

## Evidence

- Before: the fake Herdr recorded the repo coordinator (t99) for A's ready notices, mixed decisions, steps, repairs, advisories, approval and merge.
- After: 12 scoped notice tests pass: a three-way ready split, a moved ticket, an ended initiative coordinator, a stale worktree identity, an uncertain paste, asker versus fallback, both merge timings, and unrelated repos unchanged.
- `scripts/gate.sh` exited 0 (996 Rust tests, 604 window).

Nothing to try yet: no scoped coordinator can be started until the launcher (skills sk-e21) and the window (docket-8i6.4) land.

## Merge Danger

**Door:** two-way

**Blast Radius:** notices (every coordinator notice goes through the new resolver)

🤖 Generated with [Claude Code](https://claude.com/claude-code)

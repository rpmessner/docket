## Summary

An open ticket is now always Go (its own mark or its epic's) or in Backlog. The third state, Undecided, can no longer be produced by any command or window action.

```text
decision machine in core (repository/write/decision.rs), one table, used by every write

  new ticket                         approved epic above it -> Go via the epic; otherwise Backlog
  reopen / update to open / Bring back   same rule; says which it did
  Remove go on a ticket              inherits from an approved epic if it can, else Backlog
  clear, park or close an epic       children with their own mark keep it; the rest fall back
                                     to another approved epic or go to Backlog with a dated note
  move to another parent             re-resolved under the new parent
  a write that fails part-way        rolled back, so nothing is left parked over a live mark
```

| Also | Before | After |
| --- | --- | --- |
| Close on a build branch | cleared the shared Go mark at once: the main checkout showed the ticket open without Go until the closed file arrived | the mark stays while the main checkout shows the ticket open; the coordinator clears it with `docket check --clean-closed <id>` once the closed file is there (refuses anywhere else) |
| Closed ticket with an open blocker | the blocker showed Ready, which looked illegal | `check` warns naming both; Board and Graph show the blocker as **in review** |
| Tickets already without Go | listed by `ready --unmarked` | `check` warns per ticket; `docket park-unmarked` parks them, per repo, run by that repo's coordinator |

Backlog is still the existing deferred status; no file format changes. Who may set or remove Go is unchanged. Spec decisions 31, 33, 36 and 39 rewritten; README and the coordinator close-out step updated.

## Try it

After the coordinator installs this: tickets created without an approved epic appear in **Backlog**, not in the Go queue's undecided group, and that group stays empty. In a throwaway repo:

```sh
docket new Project --type epic --json      # status deferred (Backlog)
docket ready --unmarked --json             # []
```

## Evidence

- **Before:** `open_routes_never_lose_the_decision` failed at its first route: a new ticket came out open and undecided.
  **After:** it tries every route in the table above and none leaves an open ticket outside Go and Backlog; a real temporary Git worktree test closes on a branch and confirms the main checkout stays approved, then clears the mark with the new command and refuses it while main is open or from the worktree.
- A read-only mark store used to leave children parked while the epic's mark survived; reproduced, fixed with rollback, tested.
- Gate: `scripts/gate.sh` exits 0 on this branch, which contains the integration branch including All projects (re-run by the coordinator). No protected file changed.

Made-up data, offscreen captures of a blocker whose dependant is already Done:

| Before | After |
| --- | --- |
| new | ![graph](https://github.com/rpmessner/docket/blob/477aa8e50328bb09250bdf9b0eb79703db266334/docket-dnc.45/review-graph.png?raw=true) Graph: the open blocker reads in review |
| new | ![board](https://github.com/rpmessner/docket/blob/477aa8e50328bb09250bdf9b0eb79703db266334/docket-dnc.45/review-board.png?raw=true) Board: the same ticket, lane and card say in review |

**Not verified / left open:**
- If the owner removes Go or parks a ticket from a build worktree's command line, the main checkout's copy can still be open without Go. `check` in the main checkout warns and `park-unmarked` fixes it. Not reachable from the window.
- No other repo was migrated; each repo's coordinator runs `park-unmarked` there.

## Merge Danger

**Door:** two-way for the code; ticket files parked by it are ordinary edits that can be brought back.

**Blast Radius:** large

Every repo that uses this binary: `docket new` without an approved epic now lands in Backlog, removing an epic's Go parks its unmarked children, and `docket check` prints a warning for each legacy ticket without Go until its repo is migrated. `check` stays valid and exits as before, so commit hooks do not fail.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

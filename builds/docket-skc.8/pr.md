## Summary

Removes pre-board-cutover compatibility layers (`legacy_hold`, `GoMark`, `legacy_merge`, `legacy_answered_count`, and `show_legacy_settings_bar`) from `docket-core` and `docket-window` now that all configured repos run on the plain kanban board.

Tickets: docket-skc.8

## Evidence

- **Before:** `docket-core` and `docket-window` carried pre-board `GoMark` / `legacy_hold` / `legacy_merge` compatibility paths and tests.
- **After:**
  - Builder commit `e123bc68d` (*Retire pre-board Go and hold compatibility*) passed its focused verification before Foreman's blueprint bug stopped the run on `build/review`.
  - Clean merge against current `origin/main` verified via `git merge-tree`.
  - No live window check was run in this hand-off; full `scripts/gate.sh` should be run if desired before merge.

## Merge Danger

**Door:** two-way

Pure removal of pre-board compatibility readers; revertible in one commit.

**Blast Radius:** Low

All configured repos have already cut over to the plain board.

---
id: docket-dnc.41
title: "check fails in a worktree when a Go mark names a ticket newer than the branch"
type: bug
status: closed
priority: 1
parent: docket-dnc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "A mark for a ticket absent from the checkout no longer fails check (warning in main, silent in a worktree); regression test commits from a linked worktree; gate passes."
---

## Problem
Reported by the skills coordinator, 2026-12-13. Go marks now live in the git common directory, shared by every worktree. `docket check` in a worktree whose branch does not yet contain a marked ticket's file fails with "unknown go ticket in this checkout", and the commit hook then blocks the build. It happens whenever the owner sets Go on a ticket filed after the worktree's base. The docket-dnc.38 report named this risk; it was left as an error.

## Acceptance
- [ ] A mark whose ticket is absent from the current checkout never fails `check`: it is a warning in the main checkout and silent in a linked worktree
- [ ] `ready --go`, `capacity` and the window ignore such marks in that checkout without error
- [ ] `check --clean-go --owner` removes unknown marks only when run in the main checkout, and says so elsewhere
- [ ] Same rule for not-now entries if they exist by then
- [ ] Regression test: main checkout files and marks a ticket; a worktree based before it passes `check` and can commit

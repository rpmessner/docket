---
id: docket-3rl
title: "Pull requests: a check GitHub marks in progress but with a result shows as Pending forever"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-16
closed: 2026-12-16
close_reason: "Merged as pull request 265 at 035129c and installed; gate exited 0; tests reproduce the exact shape GitHub returned."
---

## For you

Stop a pull request showing "Pending · Waiting for checks" when every check has finished. Seen on 2026-12-16 on dotfiles pull request 99: GitHub reported one job with status IN_PROGRESS but also conclusion SUCCESS and a completion time, and its own overall verdict for the commit was SUCCESS. Docket reads the conclusion only when status is COMPLETED (`Check::result` in `crates/docket-window/src/pulls/forge/row.rs`), so the row stayed Pending and Refresh could not clear it.

Fix: a check that carries a conclusion is finished, whatever its status says; judge it by the conclusion.

## How to check

A window test with a check of status IN_PROGRESS and conclusion SUCCESS shows the row as ready for review, not Pending; the same with conclusion FAILURE shows Failing; a check with status IN_PROGRESS and no conclusion still shows Pending. `docket pull show` and the merge check agree with the window.

## Visual change

No

## Notes
- 2026-12-16 docket: Backlog: Deferred by request

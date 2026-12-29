---
id: docket-p9m.19.17
title: "A rebuilt ticket with several saved worktrees still ranks as resume, so its new build never gets a slot"
type: bug
status: closed
priority: 1
parent: docket-p9m.19
blocked_by: []
related: []
supersedes: []
discovered_from: docket-p9m.19.16
labels: []
created: 2026-12-22
closed: 2026-12-23
close_reason: "merged #530 as 21ad666d582b5f6862b929ce6c4082930722f749"
stage: "end"
---

## For you
docket-nwi.15 has had Go since 2026-12-19, and its new build is prepared, but it never gets a slot. Docket ranks it as a `resume` of its old build, while the launcher asks for a `new` start, so the grant never matches. p9m.19.16 was meant to fix exactly this, and it is installed, but this case is not covered.

## Why now
2026-12-22 about 22:35, with main 94c57ebb installed (includes p9m.19.16, #523):
- `launch.py start docket-nwi.15` gives "no slot granted for new".
- `docket ready --go` reports pickup `unclaimed`. `docket capacity` lists nwi.15 nowhere: not waiting, granted or held.
- In `~/.local/share/docket/wait-history.jsonl` every nwi.15 line since 2026-12-23T01:02Z is `job: resume`. The latest collision verdict is `unavailable_roster` (missing `pull_roster`).
- The last real build was `started` 2026-12-20T06:52Z and `freed` 07:04Z. The current preparation (`launch.py go --name docket-nwi.15-verify-slots`) was made 2026-12-22T01:41Z: worktree `docket-nwi.15-verify-slots`, branch `test/docket-nwi.15-verify-slots` at 3e2e00f5, clean, no commits.
- Two older worktrees carry the same ticket: `wip/docket-nwi.15-slot-model` (saved unreviewed work, which the brief says to build from) and `feat/docket-nwi.15-slot-proof`. One of them may be what makes the replacement check fail.

## Touches
How the slot reader decides that a prepared checkout replaces an earlier build (p9m.19.16's rule), when a ticket has several worktrees or a preparation made before that rule existed.

## Leaves alone
The collision admission policy, and resume for a live build.

## How to check
Reproduce with a ticket that has an old freed build, two extra worktrees on other branches, and a clean newer preparation: it must rank as `new` and get a grant. Then nwi.15 itself gets a grant once nwi.34 and nwi.45 merge (or shows `held_by` them, per p9m.19.13), instead of `unclaimed`.

## Risk or cost
Small to medium; the slot reader is shared by every coordinator.

## Visual change
No

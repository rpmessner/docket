---
id: docket-lqi.28
title: "Mac test runs fail at random: new fake hc scripts launch slowly"
type: bug
status: closed
priority: 2
parent: docket-lqi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 315; work_mac check docket-lqi.28-mac-1 still to confirm."
---

## For you
The Mac check passes in one ordinary run, so a pass or fail on work_mac means something about the change.

## Why now
work_mac's check of pull request 309 (2026-12-17): docket-cli's `--test remote` and `--test stalled` and docket-window's `wake::stale_claim_go` fail in parallel runs on main and on the PR, a different set each run (main: remote 11, stalled 9-10). Cause measured there: each test writes a fresh fake `hc` script, and macOS delays the first launch of a new script (140 ms alone, 2.6 s with 18 at once, then 5 ms), which exceeds the snapshot read limits. With `--test-threads=1` they pass.

## Touches
The CLI and window test helpers that write fake `hc` scripts: launch each fake once before the timed read (or reuse one per process), so the first-launch cost never counts against a read. No product timeouts change for this.

## Leaves alone
Product read limits (docket-lqi.25) and the check script's steps.

## How to check
- On work_mac, `scripts/mac/check.sh --full` (or the old step list) passes in three consecutive unmodified runs.
- On Linux the gate still passes; the warm-up adds no measurable time.

## Risk or cost
Small; test code only.

## Visual change
No

## Notes
- 2026-12-17 user: 2026-12-17 work_mac also saw stalled build_turns_agree_across_commands fail one-at-a-time on main 1f3b796e every run, and far_work mark_remove_and_park fail in parallel; check whether these are the same cause.
- 2026-12-17 user: 2026-12-17 docket-lqi.28-mac-1 (work_mac, 96cee0b8, three full runs): CLI tests pass 3/3 under load 37-72; window tests fail on issue_chat (every run, also alone) and once on global_controls; filed as docket-lqi.30.

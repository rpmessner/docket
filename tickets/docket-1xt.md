---
id: docket-1xt
title: "docket-platform op tests flake with Text file busy on their fake op script"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-22
closed: 2026-12-23
close_reason: "merged #558 as 7a422b75ccd0770afece2a6110f3cbfde73ea1b8"
stage: "end"
---

## For you
The gate sometimes fails a docket-platform `op` test for no reason in the change: the fake `op` script a test writes is still open for writing when another test thread runs it, and Linux refuses with Text file busy (ETXTBSY). A publish then fails and has to be rerun.

## Why now
2026-12-22, docket-nwi.51 (gate timing): `op::tests::reads_the_secret_from_stdout_with_no_newline_flag` failed with ETXTBSY in an optimized gate run. The builder reproduced it in the unchanged baseline binary with the three-thread `op::tests` filter (round 2 of 5), where `a_slow_op_times_out_at_the_deadline` got ExecutableFileBusy instead of TimedOut. So the race was already there, and faster tests make it likelier. The same bug was fixed for the coordinator tests in docket-hkf (pull request 279).

## Touches
The `op` test helper in `crates/docket-platform` that writes the fake op script.

## Leaves alone
What the op tests check, and the op code itself.

## How to check
Write the fake script so that no thread can run it while it is still open for writing: write to a temp name, close it, then rename, or write it once as a shared fixture (the docket-hkf fix). Run the `op::tests` filter 50 times under RUST_TEST_THREADS=3: 0 failures after, compared with the failures before.

## Risk or cost
Small. Tests only.

## Visual change
No

## Notes
- 2026-12-22 docket: Backlog: Created without an approved epic

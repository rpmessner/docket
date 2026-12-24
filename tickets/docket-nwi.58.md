---
id: docket-nwi.58
title: "The docket-window tests pile up thousands of threads and stall the desktop"
type: bug
status: closed
priority: 1
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-23
closed: 2026-12-24
close_reason: "merged #579 as 0456d745106f3dd46257d12b013cb8b2dca4ce0b"
stage: "end"
---

## For you
Running docket's tests no longer makes the desktop stutter.

## Why now
The owner reported the desktop freezing on 2026-12-23. At 22:51 EST the docket-window test program from docket-c9s.6 was using 4.9 GB of memory while `vmstat` counted 2812 runnable threads on 16 cores. Seconds later the one minute load average was 411, and it fell steadily once the program ended. The gate ran with `nice -n 19` and `RUST_TEST_THREADS=3`, so neither limit prevents this. The cause of the threads is not known. The link to that program is by timing; its own thread count was not captured.

## Touches
The docket-window tests and `scripts/gate.sh`. Reproduce first: run the test program alone and record its thread count and memory each second. Then find what starts the threads and why they pile up.

## Leaves alone
Which tests run and what they check. Skipping tests is not a fix.

## How to check
- The same measurement over a full docket-window test run shows a small, steady thread count, and memory well under 4.9 GB.
- Every test still runs and passes.

## Risk or cost
Low for users: tests only.

## Visual change
No

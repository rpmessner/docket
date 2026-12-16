---
id: docket-hlp
title: "A window test fails now and then when the gate runs under load"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-15
closed: 2026-12-16
close_reason: "Merged as pull request 252 at 8533c85; publish gate and combined gate both exited 0 at three test threads; 20 of 20 loaded runs at 2, 3 and 4 threads."
---

## For you

The gate gives the same answer every run. Today it failed and then passed on an unchanged tree three times.

## Why now

On 2026-12-15 the publish gate failed once and passed on an immediate rerun, with no change, for docket-4kb.5, docket-4kb.17 (pull request 248) and docket-4kb.23 (pull request 249). Each time other builds were compiling or testing on the machine. The failing test was not recorded: the publish step prints only the last lines, and I reran without keeping the log.

## Touches

The window input tests that depend on wall-clock timing or on a child process finishing in time (one candidate: tests that go through `input_tests/wake.rs`, which run a test in a child process). The publish step in the dispatch skill should keep the full gate log of a failed run (ask the skills coordinator).

## Leaves alone

What the tests check.

## How to check

Run the window suite twenty times while another full build runs under nice; record every failure by name; fix each cause (a simulated clock or an explicit wait on the event, never a longer sleep); then twenty clean runs under the same load.

## Risk or cost

A flaky gate teaches everyone to rerun, which hides real failures.

## Visual change

No

## Notes
- 2026-12-15 docket: Backlog: Deferred by request

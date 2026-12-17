---
id: docket-lqi.30
title: "Mac: window test issue_chat fails every run; global_controls flaky under load"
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
close_reason: "Merged as pull request 328; work_mac Mac check docket-lqi.30-check pending."
---

## For you
`scripts/mac/check.sh --full` passes on work_mac: the window test `input_tests::chat::issue_chat` passes there as it does on Linux, and `input_tests::wake::global_controls` doesn't fail under load.

## Why now
docket-lqi.28-mac-1 (work_mac, 2026-12-17, PR 315 head 96cee0b8, three ordinary full runs, load average 37–72 on 18 cores): CLI suites now pass 3/3, but every run exits 1 on window tests.
- `issue_chat` fails every run and also alone (3 of 3). After "Retry chat" the card shows "Chat didn't start. Install or update coordinator-start with issue chat support." instead of "Open chat": no launcher was given, it could not run, or it exited 2. work_mac tried a "server status" reply in the test's fake hc and a canonicalized project root; neither helped. The test came with docket-tn7. Not compared with the base: the base's window tests didn't compile then (fixed by PR 314's change).
- `global_controls` failed once in three runs and passes alone 3/3: the recorded calls lacked the `--global --focus --expect t99` line (wake.rs:2594). Probably load or timing.
The installed app is unaffected; test code only so far.

## Touches
The two window tests and, if the cause is product code, the issue chat launch path on macOS.

## Leaves alone
The CLI suites' warm-up (docket-lqi.28).

## How to check
Reproduce on Linux first if possible (macOS-like paths: /private/var symlinked temp dir, slow first exec). Then a Mac check on work_mac via mac/t28: three ordinary `scripts/mac/check.sh --full` runs at the exact head, and `issue_chat` alone.

## Risk or cost
Small; if it's a real macOS launch bug, issue chat may not start on Macs.

## Visual change
No

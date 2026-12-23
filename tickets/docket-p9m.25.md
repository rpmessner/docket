---
id: docket-p9m.25
title: "Main's gate fails: sent-back pull card tests broke after the 2026-12-23 merges"
type: bug
status: closed
priority: 0
parent: docket-p9m
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-23
closed: 2026-12-23
close_reason: "merged #563 as 80a001c7fc96bca99fc5d637671fe9bf0a8140eb"
stage: "end"
---

## For you
Main's gate passes again. Today two window tests fail on unchanged main, so every build's final gate and every main merge into an open pull request fails too.

## Why now
2026-12-23, docket-e7x.7's final gate on unchanged main 7a422b75 exited 101 (builds/docket-e7x.7/gate-fail-1.log). 1103 passed, 2 failed:
- `input_tests::pull_buttons::fitted::pull_card_ends_one_padding_below_its_content` panics at input_tests.rs:160 with "missing pull reason": on a sent-back card the "pull reason" line is no longer painted.
- `input_tests::wake::send_back::send_back_reaches_local_coordinator_when_an_unrelated_terminal_exits` fails its visible-text assertion at input_tests/wake/send_back.rs:441.

Each passed in its own pull request. They broke when several changes to the pull card and send-back merged the same morning: docket-xg4.35 (#541, fitted cards), docket-p9m.23 (#547, send-back on a stale card), docket-jh1 (#534, send-back contact), docket-xg4.43 (#548, card gap) and docket-4kb.13's pull actions.

## Touches
crates/docket-window/src/pulls/view (the sent-back card's reason line), crates/docket-window/src/input_tests/pull_buttons/fitted.rs, crates/docket-window/src/input_tests/wake/send_back.rs.

## Leaves alone
What each merged change decided: keep every one's behaviour, and change a test only where two merged expectations disagree.

## How to check
- Find which merge changed each behaviour (git bisect over main's merges), then fix so both tests pass with every merged change's intent kept.
- The full gate passes on the fix's head.

## Risk or cost
Small, but blocking: every gate fails until it lands.

## Visual change
No

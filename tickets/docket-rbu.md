---
id: docket-rbu
title: "Send-back picture test passes with an empty data directory"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-29
closed: 2026-12-29
close_reason: "stale"
---

## For you
docket's own tests pass when they run with an empty, private data directory.

## Why now
With `XDG_DATA_HOME` pointed at an empty private folder (the workaround for docket-b0g), `docket-window` `input_tests::pull_buttons::owner_unfixable_picture_offers_send_back` fails at `saved.is_some()`. It fails the same way on clean main c72a6777, and it passes with the machine's real data directory. So the test depends on something in the real data folder. Found by docket-boo.11's build on 2026-12-29.

## Touches
- That test's setup, and any other test that reads the real data directory

## Leaves alone
- How Send back works

## How to check
Run `cargo test -p docket-window owner_unfixable_picture_offers_send_back` with `XDG_DATA_HOME` set to a new empty folder. It passes, and it still passes with the real data directory.

## Visual change
No

## Notes
- 2026-12-29 docket: Backlog: Deferred by request

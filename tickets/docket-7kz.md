---
id: docket-7kz
title: "Window control test flaked once: fake server read an empty request"
type: bug
status: closed
priority: 3
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-20
close_reason: "Merged as pull request 486."
stage: "end"
---

## For you
The workspace gate doesn't fail at random in window_address::only_live_sockets_count_and_selection_is_explicit.

## Why now
On 2026-12-20, docket-663's gate at 17ee53fd failed once in that unchanged test. The fake listener got 'missing or too long window message' (EOF or no newline) while reading a small Request::Send(Graph), so the CLI failed its only-live check. The same head then passed the full gate, and all seven window_address tests pass in isolation. The machine was under heavy load (several builds and gates). Log: builds/docket-663/gate-fail-1.log.

## Touches
That test's fake server and the client write and read timing in docket-wire.

## Leaves alone
The 16 KB reply limit (docket-39o).

## How to check
Reproduce under load, for example by running the test in a loop alongside a CPU-heavy job. Find whether the client can close or time out before its request line is flushed, then fix the cause. The loop passes several hundred times.

## Risk or cost
Small; a flaky gate wastes build time.

## Visual change
No

## Notes
- 2026-12-20 docket: Backlog: Created without an approved epic

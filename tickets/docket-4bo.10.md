---
id: docket-4bo.10
title: "Remote slice 1: switch between Local and work_mac and read the far side in the real window"
type: task
status: closed
priority: 2
parent: docket-4bo
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Machine switch and read-only far side built: remote snapshot command, link state table, per-machine views, far Questions, Pull requests and Go matching Local; gate exits 0 on the integration tip; two rounds (second for visual consistency). Open: the owner trial against the real work_mac after its docket is updated."
---

## What to build
Slice 1 of docs/specs/remote.md (R1 to R8, R10): the far snapshot command in the command line (headless, versioned JSON), and in the window the Local | machine switch at the far left of the top bar, always visible, opening on Local, with a count of what waits on each visited machine. Read only on the far side: picker, Questions, Go and pull requests, each screen naming the machine, pull rows saying GitHub, empty states saying why. Link states as the spec table: connected, refreshing, stale with age, not connected with Retry, far docket missing or too old. Visited machines refresh about every ten seconds. Also update remote.md: mark R3, R5, R7, R11 and R14a as owner decisions with their question ids (see the note on docket-4bo).

## Acceptance
- [ ] Snapshot command specified in R10 exists, tested, and its JSON is documented
- [ ] Rendered tests at 658 and 1198 for the switch, a far screen, the stale and not-connected states and an empty far Go list
- [ ] Link state machine is a table with a pure step, tested
- [ ] No far writes anywhere in this slice
- [ ] Owner trial: switch to work_mac, compare a shared pull request and the empty Go list, disconnect and Retry

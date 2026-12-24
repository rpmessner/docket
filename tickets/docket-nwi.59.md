---
id: docket-nwi.59
title: "docket capacity spends 2.6 s reading projects before the slot rank"
type: bug
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: docket-nwi.57
labels: []
created: 2026-12-23
closed: 2026-12-24
close_reason: "merged #583 as 22ad90f216f5485bcb58e9b40bb5e07abb076441"
stage: "end"
---

## For you
`docket capacity --json` answers in under a second, so coordinators and the window stop spending seconds of processor time on every check.

## Why now
docket-nwi.57 (2026-12-23) made the slot history read cheap, but `capacity --json` still takes about 3.4 s wall and 4.2 s CPU even with a tiny history. Instrumented, `Machine::read` spends 2.6 s of 2.75 s in `self.projects(..)` in `crates/docket-cli/src/slots.rs`, a per-project read before the history read and rank (which now cost about 0.3 s). `ready --go` skips that path and takes 0.5 s.

## Touches
`Machine::projects` in `crates/docket-cli/src/slots.rs` and whatever it reads per project (tickets, Git, forge, Herdr). Measure first.

## Leaves alone
Slot decisions and their order.

## How to check
- `docket capacity --json` on this machine finishes in under 1 second.
- Its output is identical to before.
- verify-slots passes.

## Risk or cost
Medium: capacity feeds slot grants.

## Visual change
No

---
id: docket-dnc.3
title: "Write tickets: new, update, note, close, reopen, dep, stage"
type: task
status: closed
priority: 2
parent: docket-dnc
blocked_by: ["docket-dnc.2"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "merged in PR #12: write verbs and docket-fsm; 12 paired comparisons with foreman pass; gate passes"
---

## What to build
The write verbs with the same canonical written form and id scheme as today (decisions 6 to 9), ticket status as a transition table with a pure step function (decision 5), and the optional `stage` key with `docket stage <id> <name>` and `--clear`. A failed write exits non-zero.

## Acceptance
- [ ] Round trip: rewriting every ticket already in canonical form gives a byte-identical file
- [ ] Each write verb's resulting file equals what foreman writes for the same command, on a scratch repo
- [ ] A write to an unwritable path exits non-zero
- [ ] `stage` is stored, shown and cleared; no other key is added to the format
- [ ] The status transition table has a test per transition and per refused transition

Spec: docs/specs/docket.md (approved 2026-12-12). Design pack: docs/specs/docket.design.md.

## Notes
- 2026-12-13 user: 2026-12-12 moved from docket-dnc.2: the local-date quirk fix and its test showing old (UTC) and new (local) behaviour belong here, where dates are written.
- 2026-12-13 user: 2026-12-12 Ryan: build the docket-fsm crate here (one macro_rules macro, no dependencies: generates the state and event enums, an exhaustive match-based pure step returning effects as data, and the same rules as a const table for diagram export and generic tests) and use it for ticket status. State machines use the in-house docket-fsm crate (spec decision 5a; research: notes/2026-12-12-research-rust-state-machine-library.md).

---
id: docket-nwi.10
title: "Total and project order in machine settings, shown by `docket capacity`"
type: task
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merged as pull request 397."
stage: "end"
---

## For you
The machine's `[builds] global` keeps its value and now means the total.
## Why now
Part of the approved build-slot spec (docs/specs/build-slots.md, owner approval docket-q-ed41066d8bd1d891); breakdown approved in docket-q-d61778452a6aff67.
## Touches
See Details.
## Leaves alone
Anything outside this ticket's Details; other slices of docket-nwi.
## How to check
The Acceptance checks under Details.
## Risk or cost
Part of slot allocation for every project on this machine; see the spec's Merge-risk notes.
## Visual change
No
## Details
Draft ID D2. Spec: docs/specs/build-slots.md; pack: docs/specs/build-slots.design.md.

- Blocked by: none (parallel with D1)
- Visible: no (CLI only; window in D10, D11)

**What to build.** The machine's `[builds] global` keeps its value and now means the total. Shared = total − unparked, never below 0; guaranteed = unparked count. Add `[builds] order` (project roots, top first; unlisted last in `repos` order), read and written with the existing config editor and lock. `docket capacity` text and JSON show total, guaranteed and shared; `docket capacity set --owner` sets the total. Add an owner command to set the order (name left to the builder). Initial order docket, skills, dotfiles is written only by the owner's first set, not by migration.

**Interfaces.** Produces `SlotSettings { total, order, parked, caps }` with `shared()` and `guaranteed()`; consumed by D1, D3, D10, D11. JSON adds `total`, `guaranteed`, `shared`.

**Acceptance.**
- [ ] With total 8 and 3 unparked: "Builds: 8 in total · 3 guaranteed · 5 shared". Parking one: 8 · 2 · 6.
- [ ] 4 unparked, total 3: shared 0, guaranteed 4, text says the projects share 3 slots.
- [ ] Unset total keeps today's "no limit configured" path; malformed order is refused, not ignored.
- [ ] Unrelated settings and comments are untouched by an order write.

**Pack slice.**

```mermaid
erDiagram
  MACHINE_SETTINGS {
    int builds_global "~ total builds on this machine"
    int builds_shared "+ derived, never stored"
    list builds_order "+ ordered project roots"
  }
```

## Notes
- 2026-12-19 docket: Backlog: Deferred by request
- 2026-12-19 user: 2026-12-19 coordinator instruction:
(1) Option (a). Update the pinned owner_commands list in crates/docket-cli/tests/guard.rs for 'capacity set' and 'capacity order', and name both in the report as a guard-contract change for owner review in the PR. Put the matching dotfiles docket-owner.py MINIMUM diff in the report for the dotfiles coordinator.
(2) Reconcile onto nwi.9's docket_core::slots::SlotSettings now (merged at 5cf1ebd3). Rename nwi.10's struct to a config type (for example capacity::BuildSettings) with one tested conversion into slots::SlotSettings: listed projects first, then unlisted in repos order, named by prefix.

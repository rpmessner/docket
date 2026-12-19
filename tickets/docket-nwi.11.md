---
id: docket-nwi.11
title: "Wait history and grants on read"
type: task
status: closed
priority: 2
parent: docket-nwi
blocked_by: ["docket-nwi.10","docket-nwi.9"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merged as pull request 408."
stage: "end"
---

## For you
The per-machine append-only wait history (JSON lines in docket's user data folder) and ranking on read: any process that reads slots takes one machine lock, reads the history and the Herdr snapshot, ranks across every configured project, appends new lines, and returns grants.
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
Draft ID D3. Spec: docs/specs/build-slots.md; pack: docs/specs/build-slots.design.md.

- Blocked by: D1, D2
- Visible: no

**What to build.** The per-machine append-only wait history (JSON lines in docket's user data folder) and ranking on read: any process that reads slots takes one machine lock, reads the history and the Herdr snapshot, ranks across every configured project, appends new lines, and returns grants. Running = a `ticket=` terminal whose turn is working; ended, blocked, error and usage-limit turns hold no slot. New starts join by themselves when startable. Parking releases grants and ends waits. `docket capacity --json` lists this project's `granted` (with job, slot, expiry) and `waiting` (with place and what is ahead); `next` becomes the live grant IDs. Herdr unavailable: no grants, as today. A history write failure grants nothing and says so.

**Interfaces.** Produces `WaitLine` (shape below), `History::read/append`, capacity JSON `granted[]`, `waiting[]`. Consumes D1 `rank`, D2 `SlotSettings`. D4, D5, D8, D9, D14 and S1 consume the JSON and history.

**Acceptance.**
- [ ] Each lifecycle event in this ticket's scope writes its line: startable, waiting, granted, started, freed, left.
- [ ] Two processes reading at once with one free slot record exactly one grant.
- [ ] A quota-stalled terminal and a turn-ended terminal hold no slot; "8 of 8" only when 8 turns work (the 2026-12-18 jam, replayed with a fake snapshot).
- [ ] Parking a project with a granted job releases it and logs left; its running builds still count.
- [ ] History unwritable: no grant, capacity says "Slots paused: history not saved (reason)".
- [ ] Lines are never rewritten; a truncated last line is ignored, not fatal.
- [ ] A ticket filed under an epic's earlier Go ranks with the later of the two (Go clock).

**Pack slice.** Flow "A new start: Go to running to freed" (pack, Flows), and:

```json
{"at":"2026-12-19T14:22:05Z","event":"granted","project":"docket","ticket":"docket-abc","job":"fix_round","slot":"guaranteed","place":1,"why":"finishing","go_at":"2026-12-19T09:00:00Z"}
```

## Notes
- 2026-12-19 docket: Backlog: Deferred by request
- 2026-12-19 user: 2026-12-19 coordinator, from nwi.10's report:
(1) BuildSettings::slot_settings turns an unset total into total 0. Today an unset total means no limit configured, so nwi.11 must keep that meaning (no grants needed, or unlimited) and never rank with 0 slots.
(2) The loader fills caps for every configured project; the capacity command passes only the current repo's cap.
(3) The loader refuses duplicate ticket prefixes before ranking, because the rank keys projects by name.

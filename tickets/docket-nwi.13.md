---
id: docket-nwi.13
title: "Count everything: finishing asks, design rounds, `--self`, ungranted turns"
type: task
status: closed
priority: 2
parent: docket-nwi
blocked_by: ["docket-nwi.11"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merged as pull request 415."
stage: "end"
---

## For you
A finishing-job ask (fix round, resume, step-up, after pick) that docket refuses unless a build already exists for the ticket; the job then waits in the finishing tier.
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
Draft ID D5. Spec: docs/specs/build-slots.md; pack: docs/specs/build-slots.design.md.

- Blocked by: D3
- Visible: no (CLI and pickup data; window text is D9)

**What to build.** A finishing-job ask (fix round, resume, step-up, after pick) that docket refuses unless a build already exists for the ticket; the job then waits in the finishing tier. Design rounds join by themselves when the ticket's design is missing, incomplete or not approved (not while the owner's pick is pending), and their wait shows as waiting for a slot, not needs design. `--self` builds take a grant and hold it until report or release. A working turn with no grant counts, is logged started with ungranted, and capacity shows a warning. Map pickups worked live stay uncounted.

**Interfaces.** Produces the finishing-job ask command (name left to the builder) and pickup data: `waiting_for_slot` for design rounds and finishing jobs, + `granted`. Consumed by S1 and D9.

**Acceptance.**
- [ ] A fix-round ask on a ticket with no build is refused: "No build exists for docket-abc; it starts as new work when granted."
- [ ] A `--self` build, a round sent into a live terminal and a design round each appear in running and in the history (baseline: 16 `--self` builds and 17 live-terminal rounds uncounted in nwi.1's week).
- [ ] An ungranted working turn counts, can take the total over by one, and capacity warns "Started without a slot grant".
- [ ] needs_design with the owner's pick pending stays needs design and is never ranked.

## Notes
- 2026-12-19 docket: Backlog: Deferred by request
- 2026-12-19 user: Coordinator, 2026-12-19: nwi.11 adds an interim rule. A stopped job with no build terminal and an unclaimed ticket rejoins as a new start, keeping today's restart behaviour. nwi.13's finishing ask replaces that rule; remove it and its test there.
- 2026-12-19 user: Coordinator, 2026-12-19: capacity 'remaining' is total minus running and ignores unstarted grants. Builds saw 'remaining 1, next []' while the slot was granted to another project, and read it as a lost slot. Make remaining subtract live grants (or add a 'free' field that does), and say in text which project holds each unstarted grant.
- 2026-12-19 user: Coordinator answers (all within the approved spec, so no owner round):
1) Yes. ask/self/release as you propose. A self build with no live grant is refused, like the launcher. A self build frees on in_review or close; no report watching.
2) Take the alternative as well: a build exists if the history logged a start, a ticket= build terminal is open, OR builds/<id>/report*.md exists. Builds like 0my started before the history existed and must not rank as new work.
3) Yes: ready --go pickup reads the history (no lock, no ranking), with waiting_for_slot for ranked jobs, a new 'granted' key for a live grant, and needs_design while a pick is pending. No window change.
4) Yes, in scope: add 'free' (total - running - live grants) to the JSON and a 'Granted, not started: <id> (<project>)' text line naming every project's unstarted grants. Leave 'remaining' as is for the launcher.
- 2026-12-19 user: Coordinator, 2026-12-19: merge order. Skills must first accept pickup 'granted' (go-state.py PICKUPS) and let check_round_pickup accept granted/waiting_for_slot for asked finishing jobs. Asked skills (t2j7) to ticket it. Hold this PR's merge until that lands.
- 2026-12-19 user: Coordinator: one addition in your area, found live. 'docket stalled' (docket-core stalled.rs account_at → capacity.slot_waits) takes slot waits from the old count pass, which skips prepared, claimed tickets, so a briefed ticket waiting in the slot history reads 'stalled' (Nothing is working on this). Coordinators then held such tickets to quiet the Stop hook, and a hold logs 'left', which drops them from the queue. Make stalled account any ticket with a waiting row in the slot history as waiting_for_slot (with its place), whether or not it's prepared. Same source as your ready --go pickup. Add a test: a claimed, briefed ticket at place 3 is waiting_for_slot, not stalled.
- 2026-12-19 user: Coordinator, 2026-12-19: resumed in t31b for the #415 conflict round (merge the tip, keep #414 grant notices and #418 grant totals, regate, report-r2). sk-vk9 merged, hold released.

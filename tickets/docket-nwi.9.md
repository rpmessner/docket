---
id: docket-nwi.9
title: "Slot rule core: lifecycle machine, pure rank and its replay"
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
close_reason: "Merged as pull request 392."
stage: "end"
---

## For you
In core, with no IO: the job slot lifecycle as one `docket_fsm::machine!` (states, events, refusals from the spec table), and a pure rank that takes waiting jobs, occupied slots, settings and paused projects and returns grants.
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
Draft ID D1. Spec: docs/specs/build-slots.md; pack: docs/specs/build-slots.design.md.

- Blocked by: none
- Visible: no
- Why first: prefactor everything else stands on, and the riskiest unknown (whether the real rule reproduces nwi.7 and lending removes idle slots).

**What to build.** In core, with no IO: the job slot lifecycle as one `docket_fsm::machine!` (states, events, refusals from the spec table), and a pure rank that takes waiting jobs, occupied slots, settings and paused projects and returns grants. Two passes: guarantee pass (an unparked, unpaused project with a waiting job and nothing granted or running, longest since its last start first; reclaiming a lent slot comes before finishing work elsewhere), then shared pass by the 8 tiers, under repo caps. Lending is implicit: no slot is held back for an idle project. Also build the rank's inputs from loaded repositories: unblock count (open Go waiters through `blocked_by` or a hold target, depth 3, all configured projects, no parent links), the Go clock (later of epic Go and child filing day), priority, size (medium when missing). Port nwi.7's 11 prototype tests, and add a replay test over a fixture trimmed from nwi.7's timeline.

**Interfaces.** Produces: `Job { ticket, project, kind, priority, size, go_at, unblocks }`, `JobKind { New, DesignRound, FixRound, Resume, StepUp, AfterPick, SelfBuild }`, `Grant { ticket, project, kind, slot: Guaranteed | Shared | Lent, why }`, `rank(jobs, occupied, settings, paused, last_start) -> Vec<Grant>`, `unblock_counts(repos) -> map`, lifecycle `State`/`Event`/`Effect`. Consumes: `SlotSettings` from D2 (a plain struct; a test double is fine until D2 lands).

**Acceptance.**
- [ ] The lifecycle table matches the spec row for row, including refusals (granted + ranked again; running + slot needed elsewhere).
- [ ] Rules hold in tests: never over the total; no free slot while an eligible job waits; a project with waiting work and no slot is served before any shared grant; paused and parked projects get no grant; a running job is never returned as preempted; a new start is never granted while finishing work waits, outside the guarantee pass.
- [ ] Tier order is exactly: finishing, unblocker, unblock count, project order, priority, size, time since Go, ticket ID; later tiers order finishing work too.
- [ ] More unparked projects than the total: guaranteed grants go longest-waiting first until full.
- [ ] Replay, lending off, total 8: Go → start p90 docket 0.91 h, skills 1.20 h, dotfiles 0.80 h, and the prototype's grants.
- [ ] Replay, lending on: minutes with a free slot and work waiting drop from 305 to 0; docket slot-wait p90 below 4.9 minutes.
- [ ] Unblock count ignores parent and child links, stops at depth 3, counts waiters in other projects, and counts only open Go waiters.

**Pack slice.** Lifecycle (all new):

```mermaid
stateDiagram-v2
  s0: Not startable
  s1: Waiting for a slot
  s2: Granted
  s3: Running
  s4: Stopped, slot freed
  s5: Done
  [*] --> s0
  s0 --> s1: becomes startable
  s1 --> s2: docket grants a slot
  s1 --> s0: blocked, held, Go removed or parked
  s2 --> s1: grant unused for 10 min
  s2 --> s0: blocked, held, Go removed or parked
  s2 --> s3: turn seen working
  s3 --> s4: turn ended, blocked, errored or quota
  s4 --> s1: coordinator asks for a round or resume
  s4 --> s5: reported or closed
```

## Notes
- 2026-12-19 docket: Backlog: Deferred by request
- 2026-12-19 user: 2026-12-19 coordinator: tier 8 (ticket ID) uses natural order, as docket's Go queue does, not the bytewise order the nwi.7 prototype used. Replay: the same p90s (docket 0.91 h, skills 1.20 h, dotfiles 0.80 h) and slot waits. 21 of 682 grants reorder among same-epic siblings with equal Go clocks, pinned in the test. Lending-off idle is 305.6 min (was 305.3). This replaces the Acceptance line's 'and the prototype's grants'.
- 2026-12-19 user: 2026-12-19 coordinator correction: natural order moves 16 grants, not 21. The 21 counted list positions. 666 of 682 grants match the prototype; the 16 are pinned in the test.

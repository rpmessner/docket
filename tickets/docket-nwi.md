---
id: docket-nwi
title: "Wayfinder: allocate build slots so approved work isn't blocked"
type: epic
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:map"]
created: 2026-12-18
closed: 2026-12-30
close_reason: "Dropped by the owner, not delivered"
---

## For you
A wayfinder map for allocating build slots intelligently, so approved work isn't blocked and the whole pipeline moves faster. The end of the map is a spec plus design pack, ready for to-tickets. No code in this effort.

## Why now
The 8 build slots shared across docket, skills and dotfiles go first come, first served. On 2026-12-19 docket took all 5 free slots in one sweep. Twenty docket tickets sit behind one ticket, ranking doesn't favour unblockers, fix rounds compete with new builds, and design-round waits show as needs_design instead of waiting_for_slot.

## Touches
Nothing yet: decisions only. The spec will cover `docket capacity` and its ranking, and the dispatch go-queue.

## Leaves alone
The global limit's value, and how a build is counted (one actively working build is one slot).

## How to check
Every decision ticket below is closed with its answer, Not yet specified is empty, and the spec and design pack are linked here.

## Risk or cost
Planning only: a handful of coordinator sessions plus two research runs.

## Visual change
No

## Details

### Destination
A spec plus design pack (`tight-spec` format) for how docket decides which waiting ticket in which project gets the next build slot: docket capacity and ranking, plus the dispatch go-queue. Ready for to-tickets. No code in this effort.

Draft for owner approval: spec `docs/specs/build-slots.md`, design pack `docs/specs/build-slots.design.md` (slot lifecycle model files in `builds/docket-nwi/evidence/slots-model/`).

### Map notes
- Skills: `grilling`, `domain-modeling`, `principles` (state-machine-skeleton for the ranking rule), `design-pack` at the end.
- Owner decisions, round 1 (docket-q-1a4336b87308163c, all recommendations accepted):
  - Rank order, highest first: finishing work already in flight; unblockers; at least one slot per project with waiting approved work; then priority; then time since Go.
  - Docket ranks every project's waiting work on this machine and gives each coordinator the tickets it may start. Coordinators don't negotiate.
  - A slot stays one actively working build. Weighting by model or CPU comes later.
  - Review-bandwidth backpressure is open, but not in this effort.
- Owner decision on Jev (docket-q-0783cc682923f858): Jev scores fuzzy per-ticket inputs once, and a fixed, testable rule ranks from the recorded scores. The rule still runs without Jev.
- Privacy: no work_mac ticket text goes to an outside service without the owner's say.

### Decisions so far
- [What counts as finishing work, and how it uses slots](docket-nwi.3): work on a ticket whose build already exists goes first, in a normal slot; no reserved slots, no preemption; design rounds take slots like new starts.
- [The fair-share rule between projects](docket-nwi.5): each project with startable Go work is guaranteed one slot, which a running build of its own meets; the longest-waiting project goes first; caps are an optional ceiling; finishing work outranks the guarantee.
- [What Jev can score, at what cost, and whether it runs locally](docket-nwi.2): about $0.0001 and under 0.25 s per ticket. Good for the model a ticket needs and for size buckets, weak for unblock value (count that from dependency edges). Can't be self-hosted, so ticket text leaves the machine.
- [Which per-ticket scores Jev produces and how they're stored](docket-nwi.6): the model a ticket needs and a size bucket, scored at Go and stored with the pinned Jev model ID. An override wins; the default is medium on the default builder. Opt-in projects only, never work_mac. Size is a late tie-break, smaller first.
- [What docket already knows for ranking waiting work across projects](docket-nwi.1): today each project ranks alone by priority, then ID. Rounds and design rounds bypass `next`, and `--self` builds aren't counted. Docket records no wait history (when a ticket became ready or got a slot). Docket's p90 from Go to start is 54 h.
- [How unblock value is measured](docket-nwi.4): count the open Go tickets waiting through blocked_by or a hold, transitively to depth 3 and across projects. Unblockers form one tier ordered by count. Docket refuses holds that are really slot waits.
- [Project priority for spare build slots](docket-nwi.8): each unparked project's guaranteed slot sits outside the build limit, so the total is the limit plus the number of unparked projects. This replaces nwi.5's counting. Spare slots go strictly by an owner-ordered project list, parked projects get none, and finishing work still goes first. The order is set in the window.
- [Replay of last week's queue through the rule](docket-nwi.7): slots weren't the cause of last week's long waits; replayed, every project starts almost at once. Owner added: lend empty guaranteed slots, keep 8 in total, a build holds a slot only while its turn is working, record a per-machine wait history, start a child's clock at the later of its epic's Go and its filing, order docket > skills > dotfiles, and break the last tie by ticket ID.

### Not yet specified
- Counting everything: fix rounds, resumes, design rounds and rounds sent into live terminals start outside `next`, and `--self` builds don't count in `running` (docket-nwi.1).
- Notices: how a coordinator learns that a slot it was granted is free, and how a ticket waiting for a slot is shown (design rounds included).
- Grants that go unused: how long a granted slot is held for a coordinator that doesn't act, and what happens next.
- The machine boundary: slots per machine versus across machines (desktop, work_mac).
- Later weighting: by model cost, CPU-heavy gates, quota.
- Review backpressure: owner-approved open question, parked outside this effort's spec.

### Out of scope

## Notes
- 2026-12-18 user: 2026-12-19 owner-chat: owner asked for project priority (one slot per unparked project, the rest filled from the prioritized project). Not in docket-nwi.5's answer (spare slots go by global ticket rank, parked projects not addressed). Filed docket-nwi.8 as a grilling ticket; the replay (docket-nwi.7) now waits on it.
- 2026-12-19 user: 2026-12-19 owner (docket-q-ed41066d8bd1d891): spec docs/specs/build-slots.md approved, yes to all five. Unblockers rank above project order (project order breaks ties within a tier); a lending project reclaims its slot before other projects' finishing work; the owner sets the total (8) and parking never changes it; Jev scores live beside the Go mark; ungranted working turns count with a warning.
- 2026-12-30 user: [instruction dccd25e45996] The owner agreed in chat on 2026-12-30 (Backlog grooming, answer "yes"): close docket-nwi.70 and docket-nwi.71 without finishing them, because they only serve the deleted workflow scripts. Then close the epic docket-nwi, after checking that no other child is open. Reason to record: dropped by the owner, not delivered. Keep both branches (feat/docket-nwi.70-slot-show at 213f26aa, chore/docket-nwi.71-document-gates at b6fbe99c). Remove a worktree only if it has no uncommitted work; otherwise leave it and tell owner chat (t109n). docket-uba.8, docket-uba.9, docket-e8q and docket-el7 stay in Backlog.
- 2026-12-30 user: [instruction dccd25e45996 acting] closing nwi.70, nwi.71, then epic
- 2026-12-30 user: [instruction dccd25e45996 done] docket-nwi.70, docket-nwi.71 and epic docket-nwi closed: Dropped by the owner, not delivered; both worktrees clean and removed; branches kept at 213f26aa and b6fbe99c

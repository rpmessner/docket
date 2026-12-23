---
id: docket-p9m.19.12
title: "Collision claims never release after a design round is retired or its ticket closes"
type: bug
status: closed
priority: 1
parent: docket-p9m.19
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-22
closed: 2026-12-22
close_reason: "Merged in #516 (f8e36412): a finished build's claim releases once its build is gone"
stage: "end"
---

## For you
With collision enforcement on, a retired design round or a closed ticket stops blocking other builds. Today its claim stays forever and a later build on the same files waits with free slots.

## Why now
2026-12-22: the Mac checks session found a build on a work project waiting with free slots, verdict unknown_footprint (candidate false). It was blocked by five retired design rounds (no worktree, branch, terminal or pull request) and two closed tickets: one whose pull request merged and one closed design round. No supported command releases these claims.

## Touches
Paths: crates/docket-core/src/doc/loop_record.rs, crates/docket-core/src/slots/collision/git.rs, crates/docket-core/src/slots/reading.rs, crates/docket-core/src/slots/reading/collision_model.rs

A started claim is dropped only when `LoopRecord::abandoned()` finds a last stage move to `end` with reason `retired without a pull request` and evidence starting `retire --`, or when a pull request handoff is seen. Dispatch's `closeout.py retire --design-round` writes no such line; with `--discard-design-branch` it writes a different reason. Older dispatch writes no stage log at all. Closed tickets are not checked.

Release a started claim when the ticket's build is gone (no worktree, no branch, no live terminal, no open or unmerged pull request) and either the ticket is closed or the build's loop record ends in any retire. Do not key it on one exact reason string.

## Leaves alone
What a live build or open pull request claims; the unknown footprint rule for new tickets (docket-p9m.19.10); dispatch's retire wording (a skills follow-up may still log design-round retires to `end`).

## How to check
- From fixtures: a design round retired with no worktree or branch left no longer blocks a later ticket on the same paths.
- A closed ticket with no build and a merged pull request no longer blocks.
- A design round retired while its worktree still exists still blocks.
- `verify-collisions` passes, with the release added to the model.

## Risk or cost
Medium: releasing too early lets two builds edit the same files. The release needs the build gone, not only the ticket closed.

## Visual change
No

## Notes
- 2026-12-22 user: 2026-12-22 mac checks session (mac/t28), a work project on the Mac: between 16:44 and 16:47Z docket granted slots to three new builds with no Paths list (unknown footprints), while the one build with a full Paths list got none. That build's 16:51:52Z verdict: job design_round (really the build after an owner-approved design, see docket-nwi.45), unknown_footprint, candidate false, blocked by 7: four held retired design rounds, two closed tickets, one waiting on a question. So the build after a finished design round counts stale started claims that new admission does not (or the unknown-candidate-alone rule lets new ones through). Check both paths use the same released-claim rule; the fix must make them agree. The project needs this for a beta in the week of 2027-01-04.
- 2026-12-22 user: 2026-12-22 mac checks session, second case on the same work project: a second build after an owner-picked design (picked about 17:25Z, brief ready, 12 slots free) gets no slot. The coordinator there read its verdict at 17:26:01Z as unknown_footprint, candidate false, with the ticket itself among its own blockers, plus two closed tickets and five held or finished design rounds. The Mac's wait-history.jsonl from 17:25:02 to 17:26:10 shows job design_round, unknown_footprint, candidate true, 10 to 12 blockers without itself, alternating with unavailable_roster. Add a test that a ticket never appears in its own blockers, in both the reader and the recorded verdict. Six approved tickets there now wait on this fix, for a beta in the week of 2027-01-04.
- 2026-12-22 user: 2026-12-22 correction from the mac checks session: the second build did not block itself. The 17:26:01Z line belonged to the first stuck build, which lists the second as a blocker. The second build's own verdicts were candidate true, 10 blockers, no Paths at the time (it has a Paths list now). Keep the self-blocker test as a guard only; it is not evidence of a bug. The rest stands: the first build has Paths and is blocked by finished design rounds and two closed tickets.

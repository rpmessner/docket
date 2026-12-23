---
id: docket-nwi.15
title: "Formal check: never over the total under concurrent readers"
type: task
status: closed
priority: 2
parent: docket-nwi
blocked_by: ["docket-nwi.11","docket-nwi.12","docket-nwi.27"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-23
close_reason: "merged #564 as 178db9e8f56b7ed44f3cf5523db252f2f4bf4dd9"
stage: "end"
---

## For you
A test that proves the slot count can never go over the machine's total, even when two docket windows or commands read and grant at the same moment. If a later change breaks that, the test fails before it merges, instead of a machine running more builds than it allows.

## Why now
Part of the approved build-slot spec (docs/specs/build-slots.md, approved in docket-q-ed41066d8bd1d891; breakdown in docket-q-d61778452a6aff67). Collisions already has the same kind of proof (the verify-collisions skill, pull request 505). Work for this one was started on 2026-12-21 and saved, unreviewed, on branch `wip/docket-nwi.15-slot-model` (commit 53100828: a `verify-slots` skill, a capacity model of about 1,250 lines, and a slot lock test). An older proof attempt is on `feat/docket-nwi.15-slot-proof` (9b45cf08, an idle-launch counterexample). docket-nwi.32 and docket-nwi.33 fixed gaps that work found.

## Touches
Paths: .agents/skills/verify-slots/, .claude/skills/verify-slots, crates/docket-core/src/slots/reading/capacity_model.rs, crates/docket-core/src/slots/reading.rs, crates/docket-cli/tests/slot_lock.rs

A repo-local `verify-slots` skill, like `verify-collisions`: a model of the slot machine that explores every order in which two readers can take the machine lock, read, grant, redeem and finish, and checks that granted plus running never exceeds the total. Tickets that are only waiting don't count.

## Leaves alone
How slots are granted, unless the check finds a real overflow; then it is reported, not fixed here.

## How to check
- `verify-slots.sh` passes, and says how many states it explored.
- Planting an overflow (for example, a grant that skips the count) makes it fail with a short trace.
- Any assertion that pins a known gap names that gap, as in the collision skill.

## Risk or cost
Test only; it slows the gate by the time the model takes, which is kept out of the default test run as with collisions.

## Visual change
No

## Notes
- 2026-12-21 user: 2026-12-21 coordinator t5cg: the owner marked step docket-s-0b28a95487323b97 cannot do ('reads like a fragment'). The body is rewritten to say what the check proves; a build takes it over from the saved branch.
- 2026-12-22 user: 2026-12-22 coordinator t5cg, from docket-nwi.33's report: once redemption is modelled before the terminal opens, flip known gap 1 on wip/docket-nwi.15-slot-model: careful_coordinators_keep_the_property_but_a_lapse_can_pass_the_total in capacity_model.rs should require no over-total counterexample instead of pinning one. The collision skill's stale-ID seed now targets the ID guard in prepare_redemption.
- 2026-12-22 user: 2026-12-22 coordinator t5cg: not granted because collision enforcement holds it (exact_overlap on slots/reading.rs) behind the reviewed, unpublished docket-nwi.33, nwi.34 and nwi.45. It starts after those merge; its job reads as resume (an earlier build exists).
- 2026-12-22 user: 2026-12-22 coordinator t5cg: still unclaimed after p9m.19.16 was installed (94c57ebb). Docket ranks it as resume while launch asks for new; filed as docket-p9m.19.17. The prepared worktree docket-nwi.15-verify-slots is untouched (on main, no commits).

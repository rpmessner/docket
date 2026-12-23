---
id: docket-p9m.19.10
title: "Collisions: an unknown footprint may start alone"
type: bug
status: closed
priority: 2
parent: docket-p9m.19
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-21
closed: 2026-12-22
close_reason: "Merged as pull request 512: with collision enforcement on, a ticket with no Paths list may start alone on an idle target with an unknown claim, which blocks every other ticket until it finishes; the formal check requires it."
stage: "end"
---

## For you
With collision enforcement on, a ticket whose Touches section lists no paths can start on its own when nothing else is in flight, as the spec says, instead of waiting for a slot forever.

## Why now
The formal check in pull request 505 (docket-p9m.19.3) found and pinned this gap. The owner chose to file both gaps under the collisions epic (docket-q-bba744988f7e7f6d, 2026-12-21).

## Touches
Paths: crates/docket-core/src/slots/, crates/docket-core/src/collision/, crates/docket-core/src/slots/reading/collision_model.rs, .agents/skills/verify-collisions/SKILL.md

`AdmissionGrant::checked` accepts only `CollisionVerdict::Clear`, while `evaluate` returns `UnknownFootprint { candidate: true }` for a candidate without `Paths:` even when nothing else is in flight. Spec docs/specs/collision.md decision 3 says "An unknown candidate alone may start with an unknown claim." Admit that case with an unknown claim, which then blocks every other ticket until it finishes.

## Leaves alone
Tickets with paths; record-only mode; what an unknown claim blocks.

## How to check
- A ticket with no `Paths:` and nothing in flight is granted under enforcement. The same ticket with anything else in flight still waits.
- While it holds the unknown claim, no other ticket is granted.
- In the formal check, `an_unknown_footprint_serializes` now requires the grant, and gap 1 leaves the skill's known gaps list (`verify-collisions.sh` passes).

## Risk or cost
Small to medium: admission for every project under enforcement. Getting it wrong could let an unknown footprint overlap something.

## Visual change
No

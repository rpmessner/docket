---
id: docket-nwi.52
title: "A fresh build that reports idle on turn zero frees its slot, so two builds hold one slot"
type: bug
status: closed
priority: 1
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: docket-nwi.15
labels: []
created: 2026-12-23
closed: 2026-12-24
close_reason: "merged #596 as d44c67202d60fee5dc895f059992eed7f761973c"
stage: "end"
---

## For you
A build slot can't be handed out twice. Today, a fresh terminal that briefly reports idle on its first turn frees its slot, so a second ticket gets it, and for a while both count against a limit of one.

## Why now
2026-12-23, found by docket-nwi.15's slot verifier (`.agents/skills/verify-slots/`, the `lapsed_grants_and_failed_launches` and startup searches) and confirmed through the real CLI with fake Herdr (`crates/docket-cli/tests/slot_lock.rs:289`). The shortest sequence, with a total of 1:
1. Apple redeems its grant and opens a labelled terminal with no agent status yet. A reader logs `Started`.
2. The same terminal reports `Idle` on turn zero. A reader logs `Freed` for Apple and grants Pear the slot.
3. Apple's same turn reports `Working`. Readers count Apple as running again, and Pear still holds a live grant: 2 > 1.

`turn_evidence` accepts the labelled no-status terminal as working (`crates/docket-core/src/slots/reading.rs:1108`); `event` then treats idle while `Running` as `Freed` (`reading.rs:631`).

## Touches
crates/docket-core/src/slots/reading.rs (startup and idle handling); the verify-slots model and slot_lock.rs, which pin it today.

## Leaves alone
Grant IDs, expiry and redemption (docket-nwi.32, docket-nwi.33); collision admission.

## How to check
- The pinned verify-slots sequence and `slot_lock.rs` startup test flip from "overflow found" to "bound holds", and the full verify-slots run passes.
- A build that really goes idle after working still frees its slot.

## Risk or cost
Medium: slot accounting is shared by every repo's builds.

## Visual change
No

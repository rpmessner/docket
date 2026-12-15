---
id: docket-86l
title: "Design changes need a recorded design approval before build and captures before merge"
type: feature
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-jei"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Spec written from the owner answers (marked tickets only; a pick is the approval; refuse Approve until captures are complete): docs/specs/design-approval.md with state tables, launcher contract and six slices. Enforcement is the slices, filed separately."
---

## Why
Owner, 2026-12-14: "we need to engineer into our process/harness that design revisions need to complete a design pass and present it to the owner and that any design changes that need to be merged should present screenshots". Cause: docket-av0 and docket-2cn changed how the window looks from an agent-written critique, with no mockup shown to him; Go on a ticket and Approve on a pull request stood in for design review.

## What (docket side; the skills side is with the skills coordinator)
1. A way to mark a ticket as a design change, and a recorded design approval: an owner answer to a question that carries the proposed look as images. A design ticket without that answer is not ready for dispatch (docket ready says why).
2. A check, in the gate or the pull request path, that a pull request touching what the window draws has before and after captures in its body and names its design approval; otherwise it is reported as not ready for Approve on its card.
3. The question card shows the proposal images (shares the image work with the pull request card ticket).

## To decide in tight-spec, with the owner
- What counts as a design change (which paths or which label), so small fixes are not blocked
- Whether the check is a refusal or a visible warning on the card
- Where proposal images live (the pr-assets branch today)

## Acceptance
- [ ] A design ticket cannot be dispatched without the owner's recorded design answer
- [ ] A pull request that changes the window without captures is flagged on its card before Approve
- [ ] Non-visual work is unaffected

## Notes
- 2026-12-14 docket: Backlog: Deferred by request

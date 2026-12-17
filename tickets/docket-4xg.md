---
id: docket-4xg
title: "Pull request check accepts looks the owner described (Specified)"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-16
closed: 2026-12-17
close_reason: "Merged as pull request 294 (owner approved at 50eb60f9)."
---

## For you
A pull request whose look you described in words (a "Specified" ticket, like the far tab restyle docket-21m) can be published and shows as ready on the Pull requests screen, instead of being refused as missing a design.

## Why now
docket-21m is built, reviewed and recaptured, and its publish is refused at the last step: `docket pull check-body` reports "design ticket: missing", "Design: Specified: unexpected" and "Evidence: unapproved name in" for all 22 changes. The design review only knows tickets with a picked design option, so no Specified ticket can ever pass.

## Touches
docket-core design_review (check_body and the review it calls): treat a ticket whose visual is specified, with no design label, as approved for the changes its body names on Visual change lines and its Before/After rows; the Pull requests screen verdict for the same body.

## Leaves alone
Picked-option design checks and their proposals; the skills closeout script (it already accepts Specified and runs this check); ticket visual fields.

## How to check
Tests: a body with `Design: Specified: the owner described the look`, Visual change lines and matching rows for a specified ticket passes check-body and the screen; a row not named on a Visual change line still fails; a Specified line on a ticket that is not specified fails. Then publish docket-21m.

## Risk or cost
Small. Loosening the check wrongly would let unreviewed changes through, so rows must still match Visual change lines exactly.

## Visual change
No

## Notes
- 2026-12-16 docket: Backlog: Deferred by request

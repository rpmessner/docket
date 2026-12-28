---
id: docket-nwi.68
title: "Give prepared design rounds a design-round slot, not a build slot"
type: bug
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-27
closed: 2026-12-27
close_reason: "Merged in #645"
stage: "end"
---

## For you
docket sometimes gives a "build" slot to a ticket whose design round is already prepared. The launcher can't use a build slot for a design round, so the slot sits unused until it runs out, and the ticket waits longer.

## Why now
docket-nwi.66 found a lapsed grant of this kind in the slot history (case 3). Skills checked their side (sk-xr6.123): a prepared design round refuses a `new` grant and redeems only `design_round`, and skills never asks for `design_round`, because design rounds join the line automatically. So docket issued the wrong job kind while `docket ready` showed `needs_design` / `missing`.

## Touches
- How docket picks the job kind for a grant when the ticket's design round is prepared (slot ranker and grant code in docket-core).

## Leaves alone
- Grants for builds, fix rounds and builds after a pick.
- The skills launcher.

## How to check
- A ticket whose design round is prepared and still waiting for its pictures gets a `design_round` grant, never `new`.
- A replay of the docket-nwi.66 case 3 history shows the corrected kind.
- The verify-slots checks pass.

## Risk or cost
Low. It touches grants, so the verify-slots checks run.

## Visual change
No

## Details
Source: docket-nwi.66 research note, case 3; skills coordinator check on 2026-12-27 (sk-xr6.123 has the regression tests on the skills side).

## Notes
- 2026-12-27 docket: Backlog: Deferred by request

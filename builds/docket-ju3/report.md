# docket-ju3 · Backlog design round

Static mockups only. I drew the Backlog list offscreen with Cairo/Pango, the bundled Geist font, the default Herdr theme and the row and button dimensions from `ac369711bf5d6f4cc193fd97e8a1815656ed47bd`. No product changes, prototype commits, live windows or scratch terminals.

Folder: `/home/rpmessner/dev/utils/docket-backlog-round/.pi/design/docket-ju3/`

## UI and evidence

Both options show eight parked tickets across atlas and studio. Compare the second atlas row before and after an approval attempt. The locks mean approval cannot proceed. Either locked button asks the coordinator for the proposal instead. The refusal leaves the ticket parked. The studio receipt shows a separate successful approval with Undo.

Changes in order for each option: `before-658`, `refused-658`, `before-1198`, `refused-1198`. The number is the list width in pixels.

### Notice → before-658, refused-658, before-1198, refused-1198

A tinted notice groups the reason and delivery status above the buttons. I recommend Notice because it separates the approval problem from the park reason without shifting the title.

Image: https://github.com/rpmessner/docket/blob/bc9ba637a1bbf7e96da50dadc4e2c961825e09fe/docket-ju3/before-658/notice.png?raw=true
Image: https://github.com/rpmessner/docket/blob/bc9ba637a1bbf7e96da50dadc4e2c961825e09fe/docket-ju3/refused-658/notice.png?raw=true
Image: https://github.com/rpmessner/docket/blob/bc9ba637a1bbf7e96da50dadc4e2c961825e09fe/docket-ju3/before-1198/notice.png?raw=true
Image: https://github.com/rpmessner/docket/blob/bc9ba637a1bbf7e96da50dadc4e2c961825e09fe/docket-ju3/refused-1198/notice.png?raw=true

### Rail → before-658, refused-658, before-1198, refused-1198

A coloured edge marks the row. A pill identifies the incomplete proposal beside the ticket ID. The line beside the actions changes from instructions to the refusal and notification result.

Image: https://github.com/rpmessner/docket/blob/bc9ba637a1bbf7e96da50dadc4e2c961825e09fe/docket-ju3/before-658/rail.png?raw=true
Image: https://github.com/rpmessner/docket/blob/bc9ba637a1bbf7e96da50dadc4e2c961825e09fe/docket-ju3/refused-658/rail.png?raw=true
Image: https://github.com/rpmessner/docket/blob/bc9ba637a1bbf7e96da50dadc4e2c961825e09fe/docket-ju3/before-1198/rail.png?raw=true
Image: https://github.com/rpmessner/docket/blob/bc9ba637a1bbf7e96da50dadc4e2c961825e09fe/docket-ju3/refused-1198/rail.png?raw=true

## Standards

No tracked diff against the requested base, so no code diff to review. Reviewed the artwork directly. Fixed the low distinction of the approval receipt with a solid finished badge. No open findings.

## Spec

Checked both widths and states: wrapped titles and reasons, complete child with all actions, incomplete child with two locked actions, epic and unapproved-parent rows without Use epic approval. Added explicit instructions for contacting the coordinator before the click. No open mockup findings.

## Risk

No persistence, wire, API, config or concurrency changes. Delivery is illustrated, not tested. The real build must only say notified on confirmed delivery and avoid treating every proposal validation error as a legacy ticket.

## Final checks and remaining work

Eight distinct PNG hashes. All eight decoded at the requested widths and matched the coordinator’s `pr-assets` commit `bc9ba637a1bbf7e96da50dadc4e2c961825e09fe` byte for byte. `git diff --check` clean. Main checkout `docket check`: valid=true, errors=[], nine unrelated claimed/nothing-running warnings. No Rust gate or product tests per design-only brief.

Coordinator: ask for the pictured choice. Leave the ticket open for the real build, including notice delivery, approval guards and the sweep exception for epics with active children.

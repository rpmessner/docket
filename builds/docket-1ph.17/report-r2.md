# docket-1ph.17 · Chat focus failure: reason in a tooltip (design round 2, draft)

Mockups only. Throwaway commit on `design/docket-1ph.17-tooltip`; do not merge. Folder: `~/dev/utils/docket-worktrees/docket-1ph.17-tooltip-design/.pi/design/docket-1ph.17/`.

**Recommend `tooltip`** (the only option; the owner asked for it). The card keeps one short red line under the actions: "Could not bring the chat forward. Hover for why." The cause and next step sit in a tooltip on that line. Retry chat is unchanged.

## Changes (each at 1198 dark and 658 light, `before.png` + `tooltip.png`)
- card-1198 / card-658: the card with the short line and no tooltip. Before is today's "Could not focus the chat. Open Herdr and try again."
- still-opening-1198 / -658: tooltip "Herdr is still opening the chat. It had not opened the terminal after 5 seconds. Wait a moment, then press Retry chat."
- exited-1198 / -658: tooltip "The chat's terminal exited before Docket could bring it forward. Press Retry chat to start it again."
- herdr-error-1198 / -658: tooltip "Herdr said: herdr-app exited with code 3: socket closed. Open Herdr, then press Retry chat."

16 pictures, cropped to the ticket card footer, made-up data.

## Findings
- The short line is the same for all three causes, so the cause is only visible on hover. A reader who never hovers sees no cause; the line says "Hover for why" to cover that.
- Mapping to code: still-opening = exit 1 past the deadline (`NotAdopted`); herdr-error = `Failed` with exit code and stderr; exited needs a new `Attempt` variant, and `focus_once` cannot tell a dead terminal today, so a build must confirm Herdr can report it.
- The tooltip uses the window's existing `Tip` look. Real tooltips follow the pointer; in the pictures it is pinned above the line, left-aligned. At 658 it covers part of the Retry chat button while open.
- Tooltips don't show on keyboard focus or touch, so the line itself must stay readable without them.
- The prototype splits the error text on the first newline (line, then tooltip text); a build would carry the two as separate fields.
- Verified: captured with the in-process `Request::Shot` renderer on fake data (no real window); the tooltip is drawn as a pinned overlay, because the capture renderer doesn't draw hover tooltips. Inspected the pictures. Not verified: real hover placement and real Herdr behaviour for each cause.

## Pictures
### card-1198
Image: https://github.com/rpmessner/docket/blob/878399a400788b0d933aebbf82e25702c7fd768a/docket-1ph.17/card-1198/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/878399a400788b0d933aebbf82e25702c7fd768a/docket-1ph.17/card-1198/tooltip.png?raw=true
### card-658
Image: https://github.com/rpmessner/docket/blob/878399a400788b0d933aebbf82e25702c7fd768a/docket-1ph.17/card-658/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/878399a400788b0d933aebbf82e25702c7fd768a/docket-1ph.17/card-658/tooltip.png?raw=true
### still-opening-1198
Image: https://github.com/rpmessner/docket/blob/878399a400788b0d933aebbf82e25702c7fd768a/docket-1ph.17/still-opening-1198/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/878399a400788b0d933aebbf82e25702c7fd768a/docket-1ph.17/still-opening-1198/tooltip.png?raw=true
### still-opening-658
Image: https://github.com/rpmessner/docket/blob/878399a400788b0d933aebbf82e25702c7fd768a/docket-1ph.17/still-opening-658/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/878399a400788b0d933aebbf82e25702c7fd768a/docket-1ph.17/still-opening-658/tooltip.png?raw=true
### exited-1198
Image: https://github.com/rpmessner/docket/blob/878399a400788b0d933aebbf82e25702c7fd768a/docket-1ph.17/exited-1198/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/878399a400788b0d933aebbf82e25702c7fd768a/docket-1ph.17/exited-1198/tooltip.png?raw=true
### exited-658
Image: https://github.com/rpmessner/docket/blob/878399a400788b0d933aebbf82e25702c7fd768a/docket-1ph.17/exited-658/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/878399a400788b0d933aebbf82e25702c7fd768a/docket-1ph.17/exited-658/tooltip.png?raw=true
### herdr-error-1198
Image: https://github.com/rpmessner/docket/blob/878399a400788b0d933aebbf82e25702c7fd768a/docket-1ph.17/herdr-error-1198/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/878399a400788b0d933aebbf82e25702c7fd768a/docket-1ph.17/herdr-error-1198/tooltip.png?raw=true
### herdr-error-658
Image: https://github.com/rpmessner/docket/blob/878399a400788b0d933aebbf82e25702c7fd768a/docket-1ph.17/herdr-error-658/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/878399a400788b0d933aebbf82e25702c7fd768a/docket-1ph.17/herdr-error-658/tooltip.png?raw=true

Commit: 776d7774 on design/docket-1ph.17-tooltip. No gate (design round).

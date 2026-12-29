# docket-1ph.17 · Chat focus failure: how the line shows it has a tooltip (design round 3, draft)

Mockups only. Throwaway commit b879da9c on `design/docket-1ph.17-affordance`; do not merge. Folder: `~/dev/utils/docket-worktrees/docket-1ph.17-icon-design/.pi/design/docket-1ph.17/`.

The short line is now "Could not bring the chat forward." ("Hover for why." is gone). The reason stays in a tooltip. Two ways to show the line has one:

- **hover-area**: the red line is a hoverable area: dashed red underline at rest, a faint red wash behind it on hover (and a pointer cursor). The tooltip opens from the whole area.
- **info-icon**: the line stays plain; a small info icon (lucide `info`, 14px, muted) sits right after it. It turns foreground-colored with a faint wash on hover, and the tooltip opens from the icon.

**Recommend info-icon.** An icon is a familiar sign for "there is more", it is visible without hovering, and it gives a separate target, so the red error text stays plain and easy to read. A dashed underline in red is easy to take for a link or a spelling error, and the cue is easy to miss on the small text at 658. The icon costs about 18px of line width, which fits at 658.

## Pictures (before.png, hover-area.png, info-icon.png in each folder)
- card-1198 (dark) / card-658 (light): the card with the short line, no tooltip. Before is today's "Could not focus the chat. Open Herdr and try again."
- still-opening-1198: tooltip "Herdr is still opening the chat. It had not opened the terminal after 5 seconds. Wait a moment, then press Retry chat."
- herdr-error-1198 / herdr-error-658: tooltip "Herdr said: herdr-app exited with code 3: socket closed. Open Herdr, then press Retry chat."

15 pictures (the cap is 16). The exited tooltip ("The chat's terminal exited before Docket could bring it forward. Press Retry chat to start it again.") is not pictured; it is the same tooltip box as still-opening with a different sentence, and round 2 showed it.

## Findings
- Pinned tooltip: the capture renderer draws no hover, so in the tooltip pictures the tooltip is pinned above the line, left-aligned, and the hover state (wash, icon color) is drawn as if hovered. Real tooltips follow the pointer. In the no-tooltip pictures the rest state shows.
- At 658 the open tooltip covers part of Retry chat, as in round 2.
- The underline is dashed, not dotted: gpui has no dotted text decoration, so the prototype uses a dashed bottom border. A build could draw dots with a custom paint if dotted matters.
- Hover-area puts the target on the text only, so it is the larger target (about 200px wide); the icon target is about 18px. Tooltips don't show on keyboard focus or touch in either option, so the line must stay readable on its own.
- Both options use the window's existing `Tip` for the box and an existing lucide icon style (a new `info.svg` was added, same set as the others).
- The prototype splits the error text on the first newline (line, then tooltip text); a build would carry two fields.
- Mapping to code is unchanged from round 2: still-opening = exit 1 past the deadline; herdr-error = `Failed` with code and stderr; exited needs a new `Attempt` variant that `focus_once` cannot tell today.
- Verified: captured with the in-process `Request::Shot` renderer on fake data (no real window), inspected the card-1198 and herdr-error-658 pictures for both options. Not verified: real hover behaviour and placement, real Herdr causes, and the other pictures beyond layout checks by crop.

Commit: b879da9c on design/docket-1ph.17-affordance. No gate (design round).

## Pictures (pinned)
### card-1198
Image: https://github.com/rpmessner/docket/blob/e751cb18926402c221fa164cc33fdc7b62fc9827/docket-1ph.17/card-1198/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e751cb18926402c221fa164cc33fdc7b62fc9827/docket-1ph.17/card-1198/hover-area.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e751cb18926402c221fa164cc33fdc7b62fc9827/docket-1ph.17/card-1198/info-icon.png?raw=true
### card-658
Image: https://github.com/rpmessner/docket/blob/e751cb18926402c221fa164cc33fdc7b62fc9827/docket-1ph.17/card-658/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e751cb18926402c221fa164cc33fdc7b62fc9827/docket-1ph.17/card-658/hover-area.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e751cb18926402c221fa164cc33fdc7b62fc9827/docket-1ph.17/card-658/info-icon.png?raw=true
### still-opening-1198
Image: https://github.com/rpmessner/docket/blob/e751cb18926402c221fa164cc33fdc7b62fc9827/docket-1ph.17/still-opening-1198/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e751cb18926402c221fa164cc33fdc7b62fc9827/docket-1ph.17/still-opening-1198/hover-area.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e751cb18926402c221fa164cc33fdc7b62fc9827/docket-1ph.17/still-opening-1198/info-icon.png?raw=true
### herdr-error-1198
Image: https://github.com/rpmessner/docket/blob/e751cb18926402c221fa164cc33fdc7b62fc9827/docket-1ph.17/herdr-error-1198/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e751cb18926402c221fa164cc33fdc7b62fc9827/docket-1ph.17/herdr-error-1198/hover-area.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e751cb18926402c221fa164cc33fdc7b62fc9827/docket-1ph.17/herdr-error-1198/info-icon.png?raw=true
### herdr-error-658
Image: https://github.com/rpmessner/docket/blob/e751cb18926402c221fa164cc33fdc7b62fc9827/docket-1ph.17/herdr-error-658/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e751cb18926402c221fa164cc33fdc7b62fc9827/docket-1ph.17/herdr-error-658/hover-area.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e751cb18926402c221fa164cc33fdc7b62fc9827/docket-1ph.17/herdr-error-658/info-icon.png?raw=true

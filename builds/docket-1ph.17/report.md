# docket-1ph.17 · Chat focus failure message (design round, draft)

Mockups only. Throwaway commit on `design/docket-1ph.17-chat-focus-message`; do not merge. Folder: `~/dev/utils/docket-worktrees/docket-1ph.17-message-design/.pi/design/docket-1ph.17/`.

**Recommend `message`** (the only option; no real alternative). Retry chat stays in its slot; only the red text under the card actions changes: a headline naming the cause, then one line with the detail and what to press.

## Changes (each at 1198 dark and 658 light, `before.png` + `message.png`)
- still-opening-1198 / still-opening-658: "Herdr is still opening the chat". Started, not picked up after 5 s; wait, then Retry chat.
- exited-1198 / exited-658: "The chat's terminal exited". Closed before it could be brought forward; Retry chat starts it again.
- herdr-error-1198 / herdr-error-658: "Herdr could not bring the chat forward" plus Herdr's own reason (`herdr-app exited with code 3: socket closed`).

12 pictures, cropped to the ticket card footer, made-up data.

## Findings
- Mapping to code: still-opening = exit 1 past the deadline (`NotAdopted`); herdr-error = `Failed` (other exit or timeout) with exit code and stderr text; exited needs a new `Attempt` variant. `focus_once` cannot tell a dead terminal today, so the build must confirm Herdr can report it.
- The headline is semibold but barely heavier than the body at this size; the build could rely on spacing or colour instead.
- Wording is a prototype. The herdr-error reason is whatever Herdr prints, so long reasons wrap.
- Verified: captured with the in-process `Request::Shot` renderer on fake data (no real window); inspected pictures at full size. Not verified: real Herdr behaviour for each cause.

## Pictures
### still-opening-1198
Image: https://github.com/rpmessner/docket/blob/7a6884b7b3bb72f4c685c2e28a058a029d5a6d6f/docket-1ph.17/still-opening-1198/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7a6884b7b3bb72f4c685c2e28a058a029d5a6d6f/docket-1ph.17/still-opening-1198/message.png?raw=true
### still-opening-658
Image: https://github.com/rpmessner/docket/blob/7a6884b7b3bb72f4c685c2e28a058a029d5a6d6f/docket-1ph.17/still-opening-658/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7a6884b7b3bb72f4c685c2e28a058a029d5a6d6f/docket-1ph.17/still-opening-658/message.png?raw=true
### exited-1198
Image: https://github.com/rpmessner/docket/blob/7a6884b7b3bb72f4c685c2e28a058a029d5a6d6f/docket-1ph.17/exited-1198/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7a6884b7b3bb72f4c685c2e28a058a029d5a6d6f/docket-1ph.17/exited-1198/message.png?raw=true
### exited-658
Image: https://github.com/rpmessner/docket/blob/7a6884b7b3bb72f4c685c2e28a058a029d5a6d6f/docket-1ph.17/exited-658/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7a6884b7b3bb72f4c685c2e28a058a029d5a6d6f/docket-1ph.17/exited-658/message.png?raw=true
### herdr-error-1198
Image: https://github.com/rpmessner/docket/blob/7a6884b7b3bb72f4c685c2e28a058a029d5a6d6f/docket-1ph.17/herdr-error-1198/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7a6884b7b3bb72f4c685c2e28a058a029d5a6d6f/docket-1ph.17/herdr-error-1198/message.png?raw=true
### herdr-error-658
Image: https://github.com/rpmessner/docket/blob/7a6884b7b3bb72f4c685c2e28a058a029d5a6d6f/docket-1ph.17/herdr-error-658/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7a6884b7b3bb72f4c685c2e28a058a029d5a6d6f/docket-1ph.17/herdr-error-658/message.png?raw=true

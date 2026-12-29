---
id: docket-1ph.17
title: "Mac: the chat button starts the chat but still fails to focus it"
type: bug
status: closed
priority: 2
parent: docket-1ph
blocked_by: []
related: ["docket-1ph.13","docket-iw7"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-23
closed: 2026-12-24
close_reason: "merged #581 as 353650c2291b738b81c518cee7ef0c4ee41b8ee6"
stage: "end"
---

## For you
On the Mac, the chat button opens the chat and brings it to the front in Herdr. If focusing fails, the message says why.

## Why now
Seen by the owner on work_mac, 2026-12-23 about 16:20 EST, on a pull request card: the button became "Retry chat" with "Could not focus the chat. Open Herdr and try again." The chat had started. Herdr was open and showed the chat in its project's space when checked a few minutes later. docket-1ph.13 (pull request 511) and docket-iw7 (pull request 373) fixed earlier causes of the same message.

## Touches
`focus_until` and `focus_once` in `crates/docket-window/src/issue_chat.rs`. Find the cause first. Candidates, none confirmed:
- The running window predates pull request 511. Then there is nothing to fix here beyond the message. The owner step on this ticket checks it.
- Herdr took longer than the 5 second limit to pick up the new terminal. The Mac had about 15 builds running.
- `herdr-app` timed out or exited with a code other than 1, which gives up at once without a retry.
All of these show the same text and drop the real error, so record the exit code, error text and time taken.

## Leaves alone
How chats start, which terminal is chosen, and focus on Linux.

## How to check
- Tests: a terminal that Herdr picks up after more than 5 seconds is still focused or gives a message saying it is still opening; a timeout and an unexpected exit each give their own message.
- On work_mac with several builds running and Docket opened from the Dock: the chat button on a ticket with no chat opens and focuses it, 5 times in a row.

## Risk or cost
Low. A longer wait keeps the button busy for longer.

## Visual change
Yes

## Details
Only the error text changes. The owner's screenshot is not attached because it shows work project names.

## Notes
- 2026-12-23 user: 2026-12-23 owner answer (docket-q-1102403d2f0747ff): after scripts/mac/install.sh and reopening Docket from the Dock, the chat button focused the chat. The failure was the window running old code. Remaining scope: the failure message says what really went wrong (timeout, unexpected exit, Herdr error) instead of one generic message; the focus timing change is not needed unless it recurs.
- 2026-12-23 user: 2026-12-23 owner answer to docket-q-1bd4ac4ac2f7d9f9 (written): 'Maybe we can have the reason be in a tooltip instead.' Second design round: a short line on the card, with the reason (still opening / exited / Herdr error and its text) in a tooltip.
- 2026-12-23 user: 2026-12-23 owner answer to docket-q-d22e81d851105218 (written): "I'd rather just show it behind an area that makes it look like it has a tooltip, or have a tooltip icon next to it." Third design round: two options for a visible tooltip affordance on the short line, (a) the line styled as hoverable (e.g. dotted underline / hover background) and (b) an info icon beside it; drop the 'Hover for why.' text.

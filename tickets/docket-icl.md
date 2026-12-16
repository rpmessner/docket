---
id: docket-icl
title: "Pull request checklist: say why a picture failed; Retry only when it can help"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-15
closed: 2026-12-15
close_reason: "Pull request 208 merged: failed design pictures are listed one per row with the reason; Retry only on download failures, per picture. Gate 0."
---

## For you
When a pull request picture is too large for the viewer, the card says so plainly and does not offer a Retry that cannot work.

## Why now
On 2026-12-15 pull request 199 showed "Cannot check design: docket-2nt/queue1198: cannot load Before (built-before.png)" with a Retry button, and you reported "the retry button does nothing". The picture was fine on GitHub; it was 2396 by 3920, just over the viewer's limit of nine million pixels, so every retry failed the same way. The coordinator had to work out the cause from the code.

## Touches
- The checklist message when a picture fails: it gives the reason (too large and the limit, wrong format, could not download)
- Retry: offered only when trying again can help (a download failure), and it shows that it is trying
- The message sent back to the coordinator carries the same reason

## Leaves alone
- The size limit itself
- Which pictures the checklist requires
- Approve and Send back

## How to check
A disposable pull request with one picture over the limit: the card says the picture is too large and by how much, with no Retry. With a picture that fails to download: Retry is there, shows progress, and the card updates when it succeeds.

## Risk or cost
Small. The wording has to stay short enough for the narrow card.

## Visual change
Yes

## Notes
- 2026-12-15 docket: Backlog: Deferred by request

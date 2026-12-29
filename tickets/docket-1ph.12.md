---
id: docket-1ph.12
title: "Go approval cards show the picture of a visual defect, and visual bugs must be filed with one"
type: feature
status: closed
priority: 2
parent: docket-1ph
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-21
closed: 2026-12-23
close_reason: "merged #552 as 48cbad830237637749758d78aaf00fc12147d6c9"
stage: "end"
---

## For you
When a ticket asking for your Go is about something that looks wrong, its approval card shows the picture of the defect, so you can judge it without opening a file or imagining it from a description.

## Why now
Owner, 2026-12-21, on a Go approval card on the Review desk (from another project, on the Mac window). The ticket described a layout defect in words and pixel numbers and named the capture only as a file path inside its text ("picture: builds/.../evidence/before/....png"). The card showed no picture. The ticket was also marked Visual change: No, although the defect is visible.

## Touches
Two halves, both needed.
- Filing: a way for a ticket to carry pictures of a defect (questions already carry evidence; tickets do not), and a filing rule that a bug about how something looks must attach one. Decide whether filing refuses such a bug without a picture or only warns.
- The Go approval card on the Review desk: shows the ticket's pictures inline, with the existing viewer for a closer look. A picture named only as a path in the body is either shown or flagged as not attached.

## Leaves alone
What Approve and Keep in Backlog do; pull request before and after pictures; question evidence.

## How to check
A design round first, at the Review desk's real sidebar width and at 658 light: a Go approval card for a visual bug with one picture and with several, and the same card with no picture attached. The owner picks before anything is built. Then: file a visual bug with a capture, open its approval card on this machine and from another machine's tab, and see the capture on the card both times.

## Risk or cost
Medium. Pictures for a ticket need a home that works across machines and stays out of public history when the capture is private (evidence is git-ignored today, so a card on another machine may not be able to load it). The skills-side filing rule is a separate change in the skills repo.

## Visual change
Yes

## Details
The capture he sent of the card is not kept in the repo; the project and ticket it came from are not named here because this repo is public. Related: docket-1ph.9 (Review desk at sidebar width), docket-c9s.3 (how a ticket fits the larger picture).

## Notes
- 2026-12-21 user: 2026-12-21 coordinator t5cg, for docket-q-f0fd27278cc8d041: the build recommends Thumbnail strip, I recommended Lead picture. Its reasons: the strip shows at a glance whether several layouts were captured, and it takes about 90 px less height. Mine: at sidebar width the thumbnails are too small to judge a defect without a click. Filing half (builds/docket-1ph.12/report.md): a repeatable --picture on ticket new and update, validating only explicit references, and warn rather than refuse when a visual bug has no picture, because intermittent and private defects still deserve a record.

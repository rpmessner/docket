---
id: docket-c9s.1
title: "stalled and ready carry a research send-back instead of a bare turn_ended"
type: bug
status: closed
priority: 2
parent: docket-c9s
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merged as pull request 432."
stage: "end"
---

## For you
When you send research back (a review question answered with decision send_back), `docket stalled --json` and `ready --go` say so on the ticket's row, naming the answered review question and the report or round it reviewed, instead of only turn_ended plus an unreported report.

## Why now
Found by the skills coordinator (sk-tyn) on a scratch docket. Today stalled lists the ticket as needs_attention turn_ended and as unreported for the old report; ready --go shows pickup turn_ended and stale_claim true; only question ls carries kind review, status answered, answer.review.decision send_back, because stalled's unreported check (stalled/board.rs) looks only at open questions. Dispatch tells the cases apart by comparing the report's modification time with the answer time, which is fragile.

## Touches
The stalled and ready --go rows (JSON and text): a send-back field with the answered review question's ID and the report or round it reviewed; the unreported check counts a report already reviewed and sent back.

## Leaves alone
How questions are answered; the window's look (a visible change would be its own design ticket).

## How to check
Scratch docket with a report, a review question answered send_back: stalled --json and ready --go --json carry the send-back with the question ID and reviewed report, and don't list the old report as unreported. After the build writes a new report, the row shows it unreported again.

## Risk or cost
Small; JSON gains a field. Relates to docket-aig (what stalled means).

## Visual change
No

## Notes

---
id: docket-web
title: "Board epic cards clip titles and the close confirmation in a narrow pane"
type: bug
status: closed
priority: 1
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-18
closed: 2026-12-18
close_reason: "Merged as pull request 369."
---

## For you
On the Board's epic cards in a narrow pane (owner screenshot from work_mac at 41af53d4, real data, not kept), text breaks out of the cards:
- In a Finished card's close confirmation, "Close epic? Undo reopens without restoring a…" runs past the card's right edge and is cut off mid-word, with no wrap or ellipsis.
- Long Finished titles ("Navigation and views: structure the window around…") are cut by the card's bottom edge: the second line is half-hidden and the third is missing.
- In the Active card, the ID and the Copy number button drop to their own right-aligned line, apart from the "6/7 done · 1 ready · 1 approved" counts.
- The Board shows a horizontal scrollbar, and the second column of cards is cut off at the pane's right edge.
Reproduce at 41af53d4 and at the earlier release 4b7b2769, with the same narrow pane width and demo data, to see whether PR #358 (xg4.23 shared styles) or the Finished-compact work caused it.

## How to check
With demo data and the same pane width, every epic card's title and confirmation text stays inside the card (wrapped, or ending in an ellipsis with the full text on hover), no card cuts off a line, and the Board has no horizontal scroll at that width. Before and after captures at the same width.

## Visual change
Yes

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic

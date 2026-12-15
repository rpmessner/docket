---
id: docket-h46
title: "Screenshot viewer: show before and after together as pairs (optional mode)"
type: feature
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-1ob"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-14
closed: 2026-12-14
close_reason: "Paired Before/After mode in the screenshot viewer: stacked when narrow, side by side when wide, remembered choice, new and fallback cases, design questions included. Owner pick recorded on the design card. Gate 0."
---

## For you
When you open the screenshots on a pull request (or a design proposal), you can switch the viewer to show each before and after together as a pair, instead of stepping through single images.

## Why now
Owner, 2026-12-14: "when I'm looking at approval screenshots we should have before & after couplets so I can see them together (as an option)". Every visual pull request now carries before/after pairs, but the viewer shows one image at a time, so comparing means flipping back and forth.

## Touches
- The screenshot viewer opened from the pull request card ("View N screenshots") and from design question cards: a paired mode and the control that switches modes
- How pull request images are grouped: pairing a Before with its After from the pull request body's two-column table (and from a design proposal's change rows)
- Remembering which mode you last used

## Leaves alone
- The single-image mode, which stays the default until you choose otherwise
- Approve, Send back and the approval record
- How images are fetched, cached and limited

## How to check
Open a pull request whose body has a Before / After table: paired mode shows each row's two images side by side at 1198 wide and stacked or swipeable at 658, with the row's caption; "new" cells with no Before show the After alone. Arrow keys move pair by pair. A body with unpaired images falls back to single mode and says so.

## Risk or cost
Pairs are inferred from the table layout in the pull request body; an oddly formatted body could pair the wrong images. Fall back to single mode rather than guess.

## Visual change
Yes

## Notes
- 2026-12-14 docket: Backlog: Deferred by request

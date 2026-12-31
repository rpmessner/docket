---
id: docket-1au
title: "Questions say \"Chat about this\" in words again"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-31
closed: 2026-12-31
close_reason: "Merged in PR #743 (688366cf2)."
---

## For you
Questions in the Review desk say "Chat about this" in words again, instead of a bare question mark icon.

## Why now
Owner, 2026-12-31: "we don't seem to have a 'chat about htis' on questions anymore". The button is still there, but docket-euh.4 turned it into an unlabelled question mark at the bottom left on 2026-12-28. It reads as help, so it looks as if chat was removed.

## Touches
- The chat control on question cards, pull requests, your steps and results in the Review desk.
- It reads "Chat about this", or "Open chat" when a chat is already running for that ticket.

## Leaves alone
- The one filled button and the ⋯ menu on each card.
- What opening a chat does.

## How to check
- Open a question in the Review desk. "Chat about this" is readable without hovering.
- Click it. A chat about that ticket opens, and the button then reads "Open chat".
- In a narrow window the words, the ⋯ menu and the main button all still fit.

## Risk or cost
Small. The footer has less room in a narrow window.

## Visual change
Yes

## Details
Undoes one part of the docket-euh.4 design (chat as an icon), so show the owner a picture before building.

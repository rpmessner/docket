---
id: docket-zly
title: "A card that needs a written answer always shows Send answer"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-29
closed: 2026-12-29
close_reason: "Merged in #704"
---

## For you
A card that can only be answered in writing shows a dimmed Send answer button from the start. It lights up once you type, so you can see how to finish the card.

## How to check
1. Open a question that only takes a written answer. Send answer is there, dimmed, at the bottom of the card.
2. Hover it: it says to write an answer first. Clicking it does nothing.
3. Type something: the button lights up in the same spot and nothing else moves. Clear the text: it dims again.
4. Click Send answer: the answer is saved.
5. Cards with their own buttons, such as Accept or a list of choices, look the same as today before you type.

## Visual change
Specified
> there's no action button on this card:

## Details
`written_answer` in `crates/docket-window/src/questions/cards.rs` returns no button while the field is empty. On `Kind::Text` that leaves only the chat icon and the "⋯" menu. For `Kind::Text`, return the button dimmed instead, using the existing disabled button style and its reason tooltip. Check the Review desk, standalone Questions and another machine's tab.

The table in `docs/specs/controls.md` says "Question, once you type: Send answer". Add a line for written-answer cards.

The owner's screenshot is not attached because this repository is public.

- [ ] A window test: a written-answer card shows a dimmed Send answer when empty, and a working one after typing

Blocked by fm-i8x only so that it does not start during the second foreman trial.

## Notes
- 2026-12-29 user: Dependency on fm-i8x removed by owner-chat, who added it only to keep this out of the second foreman trial. That trial is over.

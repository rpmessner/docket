---
id: docket-jwf
title: "Right-click in a question's answer box opens the evidence menu, not Paste"
type: bug
status: closed
priority: 1
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: docket-56b
labels: []
created: 2026-12-18
closed: 2026-12-18
close_reason: "Merged as pull request 368."
---

## For you
Right-clicking inside a question's answer box opens the question card's own menu (its evidence documents), not the text field menu with Cut, Copy, Paste and Select all that docket-56b added (pull request 345). The evidence menu is fine on the card itself. Inside an editable field, the field's menu should win. Reported by the owner on work_mac. Seen at 41af53d4, which includes #345. The right-click menu's target for a question is Target::Question { evidence }, and the field menu has a Paste action. The card's handler likely takes the event before the editor's does.

Process gap: docket-56b's check right-clicked a bare answer box and never one inside a question card, which has its own menu. The regression test should cover a field nested in a target that has a menu of its own.

## How to check
Copy some text, then right-click inside an answer box on a question card: the menu shows Cut, Copy, Paste and Select all, and Paste inserts at the cursor. Right-click on the card outside the field: the evidence menu still opens. An input test covers both clicks on the same card, on Linux, with a Mac check on work_mac.

## Visual change
No

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic

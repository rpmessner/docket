---
id: docket-56b
title: "Right-click Paste in text fields"
type: feature
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 345."
---

## For you
Right-click in any editable text field in the window (answer boxes, notes, ticket and message editors) and choose Paste to insert the clipboard text at the cursor, replacing any selection. Owner request: "can we get a right-click paste into text areas".

## Why now
Right-click menus exist on cards, rows, chips and selected text (docket-yye, docket-4kb.20), but not on editable fields, so pasting needs the keyboard.

## Touches
The text field editor (crates/docket-window/src/editor.rs already handles the Paste shortcut) and the shared right-click menu, using the Rail kit menu style with the paste shortcut hint.

## Leaves alone
The existing right-click menus and their items; keyboard paste; read-only text. No approval or answer becomes reachable from a menu.

## How to check
Copy text elsewhere, right-click inside an answer box, choose Paste: the text lands at the cursor. With a selection, it replaces the selection. Escape or a click outside closes the menu without pasting. With an empty clipboard, Paste is disabled.

## Risk or cost
Small. Right-click must not move focus out of the field or lose the cursor position.

## Visual change
Yes

## Notes
- 2026-12-17 docket: Backlog: Created without an approved epic

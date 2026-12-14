---
id: docket-dnc.37.16
title: "Select and copy text anywhere it is shown, not only in fields"
type: feature
status: closed
priority: 2
parent: docket-dnc.37
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Text can be selected and copied in the reading pane, documents, questions, pull requests, cards, rows and notices; a click still opens; real copy and paste verified in an isolated Wayland session; gate passes."
---

Owner request 2026-12-13: 'be able to select & copy text from non-buttons, things like cards & document views'.

## Acceptance
- [ ] Text in the reading pane (ticket body, notes, documents), question and pull request text, Go and Backlog rows, Board cards, List rows and the status line can be selected with the mouse (drag, double-click a word, triple-click a line or paragraph) and copied with Ctrl+C and to the primary selection on release.
- [ ] Selection can span paragraphs within one pane; it is shown with the theme's selection colour.
- [ ] A click without a drag still does what it does today (open the ticket, press the button). Buttons and tabs are not selectable.
- [ ] Ticket ids copy as plain ids; a right-click or key to copy a row's id is optional and only if cheap.
- [ ] Selection clears on navigation and does not create history entries.

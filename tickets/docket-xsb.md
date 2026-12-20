---
id: docket-xsb
title: "Question card's 'Ask for more evidence' and 'Not now' lose their border in light"
type: bug
status: closed
priority: 2
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-18
closed: 2026-12-20
close_reason: "Merged as pull request 438."
stage: "end"
---

## For you
In light mode, a question card's 'Ask for more evidence' and 'Not now' buttons show no visible border or fill, so they read as plain text next to the bordered 'Send answer'. In dark they read as a joined pair of buttons. Seen in docket-xg4.10's captures at 55216cd4 (made-up data), already there before that change.
## Why now
Found while checking a build's captures; the buttons don't look pressable in light.
## Touches
The question card's secondary button group in the light theme (likely the joined-group fill matching the card surface).
## Leaves alone
Dark mode, which reads correctly.
## How to check
Light captures at 1198 and 658: both buttons show a control edge of at least 3:1 against the card, matching 'Send answer'.
## Risk or cost
Small.
## Visual change
Yes

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic

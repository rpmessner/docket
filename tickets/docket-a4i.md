---
id: docket-a4i
title: "Say where the Review button for a repo request actually is"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 326."
---

## For you
When a repo asks to join docket, the message tells you where its Review button actually is: in the top bar, just right of the machine tabs (Local, work_mac, my_mac, +).

## Why now
The dotfiles coordinator reported (2026-12-17) that the owner couldn't find "Review <name>" from `docket repo request`'s text "in the docket window's repo row": the button sits right of the machine tabs, not among the repo buttons at the top right.

## Touches
The wording in `docket repo request`'s next line, the CLI skill text, the README onboarding section and the docket spec line that say "repo row", plus the onboarding test's expected text.

## Leaves alone
Where the button sits and how it looks.

## How to check
`docket repo request` in a scratch repo prints the new location; no "repo row" remains in those places; the gate passes.

## Risk or cost
Wording only.

## Visual change
No

## Notes
- 2026-12-17 docket: Backlog: Created without an approved epic

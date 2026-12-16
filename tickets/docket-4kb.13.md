---
id: docket-4kb.13
title: "Pull request approval buttons keep their place and show progress inside the button"
type: feature
status: closed
priority: 1
parent: docket-4kb
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-15
closed: 2026-12-15
close_reason: "Pull request 237 merged into the integration branch at 7584215; combined gate on the identical tree e3dcc12 exited 0; installed and the window relaunched"
---

## For you

On a pull request card, Approve and Send back stay where they are while docket is working. Loading, sending and checking are shown in the button itself (a spinner and a changed label, disabled while busy), not by replacing the buttons with a line of text.

## Why now

On 2026-12-15 you wrote, looking at the pull request approval buttons: "the approval buttons should not disappear in favor of text that represents loading states, the loading states should be integrated into the button design".

## Touches

The action row of pull request cards and rows in Decisions: every state in which the buttons are replaced by text today (reading the pull request, checking design evidence, loading pictures, recording the approval, sending back, retrying). First list those states from the code with a capture of each. The control kit (Rail, docket-4kb.1) gets a busy state for its primary and secondary buttons, used here and available elsewhere.

## Leaves alone

When approving is allowed and what it records. The checklist above the buttons.

## How to check

A capture of each state at 658 and 1198: the buttons are in the same position in every one; a busy button shows a spinner and says what is happening; a button that cannot be used yet is disabled with the reason beside or under it; nothing jumps when a state changes.

## Risk or cost

A disabled Approve must never look pressable, and a busy one must not accept a second click: both are tested.

## Visual change

Yes

## Notes
- 2026-12-15 docket: Backlog: Deferred by request

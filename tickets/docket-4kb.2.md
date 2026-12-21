---
id: docket-4kb.2
title: "Hide the Decisions side with an icon toggle instead of the Focus tickets button"
type: feature
status: closed
priority: 2
parent: docket-4kb
blocked_by: ["docket-4kb.1"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-15
closed: 2026-12-15
close_reason: "Pull request 241 merged into the integration branch at 1ac434d; combined gate on the identical tree 7993c18 exited 0; installed and the window relaunched"
---

## For you

The wide layout's "Focus tickets" / "Show decisions" text button becomes an icon toggle that hides and shows the Decisions side, like a sidebar toggle, with the waiting count still visible when the side is hidden.

## Why now

On 2026-12-15 you wrote: "we have a lot of little visual issues … the board and timeline tabs could use a redesign; the list is ok, the graph could use a redesign for the controls at the top; the focus tickets button should be more like an icon that hides the sidebar; see what we can do to replace a lot of these large buttons w/ icon buttons or prettier controls; let's do another 'prettify' pass on the whole site".

## Touches

The control at the divider between the ticket views and Decisions in the wide layout, and its keyboard shortcut and tooltip.

## Leaves alone

What is hidden and shown, the divider's dragging, the narrow layout's Tickets / Decisions tabs.

## How to check

In the wide layout an icon at the divider hides the Decisions side; the same icon brings it back; the count of things waiting on you stays visible while hidden; the tooltip names the action and the key.

## Risk or cost

An icon alone may be less findable than the words: the tooltip and a stable position cover that.

## Visual change

Yes

## Notes
- 2026-12-15 docket: Backlog: Created without an approved epic

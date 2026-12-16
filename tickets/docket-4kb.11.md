---
id: docket-4kb.11
title: "Ticket reader in the Decisions side: redesign; it must cover the pane and show where scrolling content goes"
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
close_reason: "Pull request 238 merged into the integration branch at 7584215; combined gate on the identical tree e3dcc12 exited 0; installed and the window relaunched"
---

## For you

When you open a ticket in the Decisions side it is clearly one thing: it covers the whole pane, its header stays put with a visible edge, and content scrolling under the header visibly passes under something instead of vanishing.

## Why now

On 2026-12-15 you sent two screenshots of docket-4bo.6 open in the side and wrote: "the ticket view in the sidebar could use a redesign too sometimes it does not actually cover the whole sidebar so you get this mix between what the sidebar contains and the ticket and there is a header and you can scroll content and there is no real visual separation or indication so it is like content just disappears". In the second picture the line "Created … · Closed …" is cut in half under the title with no border or shadow.

## Touches

The ticket reader shown in the Decisions side and in the ticket views: its header (number, Close, title, state line, Approval), the scrolling body (Waiting on, Unblocks, Documents, body, notes), and how it sits over the list beneath it. First reproduce both faults in a headless window: the reader not covering the pane, and content clipped under the header.

## Leaves alone

What the reader contains and its actions. The document viewer.

## How to check

At the narrowest Decisions pane, 658 and 1198, with a ticket that has a 120-character title, six dependencies, twelve documents and a long body: nothing from the list beneath shows through or around the reader; the header has a visible lower edge once the body is scrolled; no line is cut in half without that edge; Close and Move to Backlog stay reachable while scrolled.

## Risk or cost

Overlaps the Move to Backlog ticket (docket-4kb.8), which adds an action to this header: that one lands first or the two rounds are shown together.

## Visual change

Yes

## Notes
- 2026-12-15 docket: Backlog: Deferred by request

---
id: docket-uba.17.4
title: "Everything opens in one drawer"
type: feature
status: deferred
priority: 2
parent: docket-uba.17
blocked_by: ["docket-uba.17.2"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-30
closed: null
close_reason: null
---

## For you
Everything you open shows in one drawer on the right, on every tab: Needs you, tickets, pull requests, documents and project settings.

## Why now
Today Needs you is an overlay on Board and a fixed panel on List and Graph, settings open inside the Projects menu, and documents open somewhere else again.

## Touches
- One drawer that covers the right side of the view, closed until you open something.
- One thing shows at a time. Opening something from inside it adds Back; Close or Esc returns to the view as you left it, with scroll and selection kept.
- Project settings, project type and confirmations open here.
- Pictures still open over the whole window; Close or Esc returns to the drawer.
- Remove the Review desk overlay and the fixed panel on List and Graph.

## Leaves alone
- What a ticket, pull request or question shows, and how you answer or approve.
- Small menus, such as status and a card's menu, still open where you click.

## How to check
- On each tab: Needs you, a pull request, its ticket, a document, a picture. Close the picture, then Back returns through each one in order.
- A half-typed answer or comment is still there after Back, Close or switching tabs.
- Open project settings from the Projects menu, change the type and confirm, all in the drawer.
- An empty Needs you says Nothing needs you. A document that cannot be read says so and keeps Back.
- If the open ticket closes or its pull request merges, the drawer updates and does not go blank.
- At 760 wide the drawer still fits and its buttons are not cut off.

## Risk or cost
Medium to high. It replaces how approving and answering are reached, so both must be tried in a real window before merge.

## Visual change
Specified
> then we can use that side drawer thing on the current board for any documetns or modal interactions

## Details
Design: docs/specs/window-frame.md. The owner picked this layout from three clickable mockups and approved the final mockup in chat on 2026-12-30, so do not file a design question.
Pictures: list-drawer.png, graph-ticket.png and narrow-settings.png in docs/specs/window-frame.

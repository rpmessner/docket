---
id: docket-euh.5
title: "Approve is a plain button on a ticket's own page"
type: feature
status: closed
priority: 2
parent: docket-euh
blocked_by: ["docket-euh.3"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-27
closed: 2026-12-28
close_reason: "Merged in #667: one-click Approve beside ⋯ on a ticket's page"
---

## For you
An open ticket shows Approve as a button. The Approval dropdown goes, and its other actions sit behind "⋯".

## Why now
That dropdown holds actions, not a value, so it looks like the wrong kind of control, and approving takes two clicks.

## Touches
- The bottom of a ticket's own page
- Where Do first and Pause sit, if Triage has added them

## Leaves alone
- What approval means and records
- The approval shown at the top of the ticket

## How to check
Open a ticket you haven't approved and approve it with one click. Open it again and take the approval back from "⋯".

## Risk or cost
Small to medium. You see pictures before it is built.

## Visual change
Yes

## Details
The two open-ticket rows of the table, and decision 15.

**Consumes:** the "⋯" menu.

- [ ] Not approved, approved, approved through its epic, in Backlog and closed each show the right button and menu
- [ ] A ticket that can't be approved yet says why
- [ ] If docket-8xg.1 and docket-8xg.2 are built: Do first is the button on an approved ticket, and Pause is behind "⋯". If not, an approved ticket has only "⋯"
- [ ] Every action on the list for this page can still be reached (check 3)

Spec: `docs/specs/controls.md`. Design pack: `docs/specs/controls.design.md`. Both approved in docket-q-5d7ea5343b7721c1; this breakdown in docket-q-7997cd0246ae714d. Look picked in docket-q-9fa0be42c5d96b9d: buttons from B, dropdowns from A. One button and a menu picked in docket-q-5360b17cf11d0d0d. Mockup: `~/.cache/owner-chat/control-mockups/index.html` ("Every control" shows each kind and state).

## Notes
- 2026-12-27 docket: Backlog: Deferred by request

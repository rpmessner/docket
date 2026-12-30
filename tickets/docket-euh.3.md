---
id: docket-euh.3
title: "One button and a menu in Backlog and Work approvals"
type: feature
status: closed
priority: 2
parent: docket-euh
blocked_by: ["docket-euh.1"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-27
closed: 2026-12-28
close_reason: "Merged in #662: one key and a floating ⋯ menu on approval rows"
---

## For you
Each ticket shows one Approve button, and the rest sits behind "⋯". No row has a filled button.

## Why now
Backlog with eight tickets shows eight filled buttons today, so nothing stands out.

## Touches
- Backlog and Work approvals rows, and Backlog's epic headings
- The "⋯" menu, used by later tickets

## Leaves alone
- Approve, which stays one click
- The confirmation before closing
- Approve all ready

## How to check
Approve one ticket with one click. Open "⋯" on another and choose Keep in Backlog, first with the mouse and then with the keyboard only.

## Risk or cost
Medium. Keep in Backlog and Move to Backlog take one more click. You see pictures before it is built.

## Visual change
Yes

## Details
Decisions 9 to 12 and 19, and the Backlog and Work approvals rows of the table.

**Produces:** the "⋯" menu, and the list of every action in the window today, saved with this ticket's records.

- [ ] First, before any change: list every action in the window and how it is reached
- [ ] Every Backlog and Work approvals action on that list can still be reached by mouse and keyboard (check 3)
- [ ] Approve takes one click (check 4)
- [ ] A refused action is dimmed and says why; one that can't apply is left out; no empty "⋯"
- [ ] Closing comes last, in red, and still asks first
- [ ] Escape closes the menu and returns to "⋯"
- [ ] A row shows one button with words, and the list has no filled button (check 2)

Spec: `docs/specs/controls.md`. Design pack: `docs/specs/controls.design.md`. Both approved in docket-q-5d7ea5343b7721c1; this breakdown in docket-q-7997cd0246ae714d. Look picked in docket-q-9fa0be42c5d96b9d: buttons from B, dropdowns from A. One button and a menu picked in docket-q-5360b17cf11d0d0d. Mockup: `~/.cache/owner-chat/control-mockups/index.html` ("Every control" shows each kind and state).

## Notes
- 2026-12-27 docket: Backlog: Deferred by request

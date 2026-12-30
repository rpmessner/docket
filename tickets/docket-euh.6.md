---
id: docket-euh.6
title: "The same controls on another machine's tab, and a last check"
type: feature
status: closed
priority: 2
parent: docket-euh
blocked_by: ["docket-euh.2","docket-euh.4","docket-euh.5"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-27
closed: 2026-12-28
close_reason: "Merged in #670: another machine's tab uses one button and ⋯ on the right of each card"
---

## For you
Another machine's cards follow the same rules as yours. Then every screen is checked, and you use it for a normal day.

## Why now
That tab has its own copies of the cards, so it would otherwise keep the old buttons.

## Touches
- Cards and rows on another machine's tab
- Anything the check finds
- The README, if it names a control that changed

## Leaves alone
- What you may do on another machine
- Local screens, unless the check finds a fault

## How to check
After a normal day, say whether you had to look for an action.

## Risk or cost
Small to medium. You see pictures before it is built.

## Visual change
Yes

## Details
Decision 22 and all of the spec's checks.

- [ ] The table holds on another machine's tab, including when it is out of contact
- [ ] Every action on ticket 3's list can still be reached, on every screen (check 3)
- [ ] Greyscale pictures of Home, Triage, Backlog, List, Graph, the Review desk and project settings: someone who hasn't read the spec names each kind (check 1)
- [ ] No pane has two filled buttons (check 2)
- [ ] The owner answers after a normal day (check 8)

Spec: `docs/specs/controls.md`. Design pack: `docs/specs/controls.design.md`. Both approved in docket-q-5d7ea5343b7721c1; this breakdown in docket-q-7997cd0246ae714d. Look picked in docket-q-9fa0be42c5d96b9d: buttons from B, dropdowns from A. One button and a menu picked in docket-q-5360b17cf11d0d0d. Mockup: `~/.cache/owner-chat/control-mockups/index.html` ("Every control" shows each kind and state).

## Notes
- 2026-12-27 docket: Backlog: Deferred by request

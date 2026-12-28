---
id: docket-euh.1
title: "The new look for buttons, dropdowns and tabs"
type: feature
status: closed
priority: 2
parent: docket-euh
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-27
closed: 2026-12-28
close_reason: "Merged in #647: controls that look like what they do"
stage: "end"
---

## For you
Buttons look raised, dropdowns are a label and a value with no box, tabs join the page below them, and icons stay quiet until you reach them. Every screen changes at once.

## Why now
This is the step that makes the controls tell themselves apart, and Home and Triage pick it up by using the shared controls.

## Touches
- The shared controls and their hover, pressed, keyboard, unavailable and busy states
- Contrast rules for buttons, form dropdowns and tabs
- Screens that draw their own copy of these controls

## Leaves alone
- Which buttons are on each screen, and their words
- Links and Hide tickets, which come next
- Layout

## How to check
Look at List, Graph, Backlog, the Review desk and project settings. In a greyscale picture you can still tell a button, a dropdown and a tab apart.

## Risk or cost
Medium. It touches every screen. You see pictures before it is built. They cover List, Graph, project settings and results, which the mockup does not show.

## Visual change
Yes

## Details
Decisions 1 to 3, 6 to 8, 17, 18 and 20.

**Produces:** the shared control for each kind, used by the later tickets.

- [ ] Every kind and state on the mockup's "Every control" sheet exists as a shared control
- [ ] Dropdowns inside forms keep a border
- [ ] Hover, press and focus move nothing else on the screen (check 5)
- [ ] Contrast in decision 17 holds for the default, a light and a low-contrast theme (check 6)
- [ ] Greyscale pictures of each screen tell the kinds apart (check 1)
- [ ] Results such as Approved stay flat and can't be focused
- [ ] Before and after pictures at normal and narrow widths, light and dark

Spec: `docs/specs/controls.md`. Design pack: `docs/specs/controls.design.md`. Both approved in docket-q-5d7ea5343b7721c1; this breakdown in docket-q-7997cd0246ae714d. Look picked in docket-q-9fa0be42c5d96b9d: buttons from B, dropdowns from A. One button and a menu picked in docket-q-5360b17cf11d0d0d. Mockup: `~/.cache/owner-chat/control-mockups/index.html` ("Every control" shows each kind and state).

## Notes
- 2026-12-27 docket: Backlog: Deferred by request

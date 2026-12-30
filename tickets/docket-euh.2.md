---
id: docket-euh.2
title: "Links and folds stop looking like buttons"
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
close_reason: "Merged in #661: links and folds stop looking like buttons"
---

## For you
History, All decisions, Results, Back and Open on GitHub become links with an arrow. Hide tickets becomes a small arrow on the heading.

## Why now
These take you somewhere or fold a list, but look the same as buttons that change something.

## Touches
- Every control that only moves you around or folds a list
- A test that stops a screen drawing its own button, dropdown, tab or link

## Leaves alone
- Where each link goes, and back and forward
- Buttons that change something
- Focus, which stays a button because it brings a terminal forward

## How to check
Open the Review desk and Backlog. Anything with an arrow moves you or folds something, and changes nothing else.

## Risk or cost
Small to medium. You see pictures before it is built.

## Visual change
Yes

## Details
Decisions 4 and 5.

- [ ] A list of every control that only navigates or folds, each changed or kept with a reason
- [ ] The whole heading folds its list, with the mouse and the keyboard, and says whether it is open
- [ ] Links and folds have an arrow, so they still read in greyscale
- [ ] The test for self-drawn controls fails on a planted example (check 7)
- [ ] Home and Triage follow the same rule if they are built by then

Spec: `docs/specs/controls.md`. Design pack: `docs/specs/controls.design.md`. Both approved in docket-q-5d7ea5343b7721c1; this breakdown in docket-q-7997cd0246ae714d. Look picked in docket-q-9fa0be42c5d96b9d: buttons from B, dropdowns from A. One button and a menu picked in docket-q-5360b17cf11d0d0d. Mockup: `~/.cache/owner-chat/control-mockups/index.html` ("Every control" shows each kind and state).

## Notes
- 2026-12-27 docket: Backlog: Deferred by request

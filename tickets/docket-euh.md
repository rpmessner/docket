---
id: docket-euh
title: "Controls that look like what they do"
type: epic
status: deferred
priority: 2
parent: null
blocked_by: []
related: ["docket-1d6","docket-8xg","docket-boo"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-27
closed: null
close_reason: null
---

## For you
Buttons, dropdowns, tabs and links each look different, and each row or card shows one button, with the rest behind "⋯".

## Why now
You wrote that "the dropdowns, buttons and tabs all look very similar; lots of buttons too". Today one function draws nearly all of them as the same box.

## Touches
- The shared controls, and so every screen
- Which actions show as buttons on rows and cards

## Leaves alone
- What each action does, and which ones ask you to confirm
- Colours, fonts and icons
- Board and Timeline, beyond what the shared controls bring

## How to check
Use docket for a normal day. You can tell what a control does before clicking it, and you never have to hunt for an action.

## Risk or cost
Medium. It touches every screen, so each step has before and after pictures.

## Visual change
Yes

## Details
Goal, decisions and checks are in the spec. Home (docket-boo) and Triage (docket-8xg) do not wait for this epic, and it does not wait for them: whichever comes second uses what is there.

Spec: `docs/specs/controls.md`. Design pack: `docs/specs/controls.design.md`. Both approved in docket-q-5d7ea5343b7721c1; this breakdown in docket-q-7997cd0246ae714d. Look picked in docket-q-9fa0be42c5d96b9d: buttons from B, dropdowns from A. One button and a menu picked in docket-q-5360b17cf11d0d0d. Mockup: `~/.cache/owner-chat/control-mockups/index.html` ("Every control" shows each kind and state).

## Notes
- 2026-12-27 docket: Backlog: Deferred by request

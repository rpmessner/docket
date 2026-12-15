---
id: docket-oa6
title: "Your steps: design pass so step instructions can be rich"
type: feature
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-14
closed: 2026-12-14
close_reason: "Rich owner steps: ordered actions with per-command Copy and Expect lines, note, warning, report request, pictures and a machine label; strict refusals at step create; inline card (owner pick A, docket-q-f19ce81345e522c2). Gate 0. Restyle to the Herdr look follows with docket-jei."
---

## Why
Owner, 2026-12-14: "do a design pass on 'your steps' that lets the design of the instructions be more rich". A step today is a line of text with a Copy button and a follow-up line. Real instructions need structure: several numbered actions, commands he can copy one at a time, what he should see after each, where to look, sometimes a picture.

## What
A design pass first (this is a design ticket: nothing is built before he picks from renders):
- What a step can contain: ordered actions, command blocks each with its own Copy, an "expect to see" line per action, notes and warnings, links to a ticket or file, images (same slideshow as pull requests), which machine it is for.
- How a long step reads in the list and when opened; how progress within a step is shown; how Done, Cannot do and Add result sit with it.
- How agents write one: the fields of `docket step create`, and what docket refuses (a step that is one unreadable paragraph, a command block without an expected result).
- Follow the look chosen in docket-jei (Herdr look, colours carrying information).

## Acceptance
- [ ] Two or three rendered options at 658 and 1198 wide with made-up steps (one-liner, a five-action step with commands, one with an image, one for another machine), shown to the owner as a design question
- [ ] After his pick: the step format, the CLI fields and the card built to match; existing steps still read

## Notes
- 2026-12-14 docket: Backlog: Deferred by request

---
id: docket-vfg
title: "Building glyph spins like Herdr's working indicator"
type: task
status: closed
priority: 3
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-19
close_reason: "Merged as pull request 403."
stage: "end"
---

## For you
The Building glyph (the yellow half circle) spins in place wherever docket shows a building ticket, like Herdr's working indicator does. That covers Graph nodes, Board cards, List and Timeline rows, and the All projects badges. With reduced motion on, it stays still, as BusyEdge already does.

## Why now
Owner request, 2026-12-18, with captures of docket's static glyph next to Herdr's spinning ones.

## Touches
The shared status glyph in the window kit (gpui with_animation, rotation), plus a window test for reduced motion.

## Leaves alone
Other status glyphs (Ready, Blocked, Done) and the glyph's colour and size; layout (a rotating glyph must not change its box, per docket-s8y).

## How to check
Open a project with building tickets: each Building glyph turns at a steady speed, close to Herdr's. Turn on reduced motion: the glyphs stop and show the half circle. A window test covers both states. Idle CPU with 10 spinning glyphs stays near what it is with them still; compare with a profiler run before and after.

## Risk or cost
A continuous animation keeps the window repainting while any building glyph is visible. Keep it to one shared animation clock, and pause it when the window is hidden or the glyph is off screen.

## Visual change
Specified
> it'd be nice if these semi-circle icons spun like the herdr ones do

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic

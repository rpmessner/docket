---
id: docket-s8y
title: "Hover-revealed icons and outlines reflow text app-wide; reserve their space in the base layout"
type: bug
status: closed
priority: 1
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-19
close_reason: "Merged as pull request 407."
stage: "end"
---

## For you
Hovering a row makes things appear that take layout space, so text reflows under the pointer. Seen on the Board's Finished cards (owner capture, 2026-12-18). Hovering "Second look pass: icon controls, Board, Timeline and Graph controls" brings in the copy-ID icon beside docket-4kb. That pushes the ID left, narrows the title, and rewraps it. The owner says many hover icons do this app-wide. Fix it at the base layout: every hover- or focus-revealed control (copy ID, row actions, chips' extra buttons and the like) gets its space reserved at all times, shown or hidden without changing size. Hover and selection outlines must not change a box's size either (drawn inside or as an overlay, not an added border width). Write that rule into the window's shared styles and design rules, so later builds follow it.

## How to check
A window test hovers each kind of row that reveals controls (Board cards, List rows, Timeline rows, PR cards, reader header, top-bar chips) and asserts every element's bounds are the same before and during hover. On Linux and on work_mac, hovering the Finished card above leaves its title wrapped exactly as before.

## Visual change
Specified
> the outlines on the board tab under finished can still cause text to reflow inside, a lot of these hover icons that come in are causing reflow app-wide, we should probably account for them in the base layout

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic

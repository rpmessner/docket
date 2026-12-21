---
id: docket-v2q.6
title: "Far tab: clicking a grid picture doesn't open the viewer after 305 + 318"
type: bug
status: closed
priority: 2
parent: docket-v2q
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 322."
---

## For you
On another machine's tab, clicking a picture in a design question's grid opens it in the viewer again (with Paired), and the work branch passes its checks again.

## Why now
Merging pull requests 305 (far tab pictures and picker) and 318 (lettered Pick buttons, steady tiles) together broke the tip at ac1b6f24, though each passed alone: `input_tests::design::grid::far_named_grid` fails because clicking `Wind/Bars-after.png` on the far tab no longer opens the viewer ("missing Paired"), and clippy's too_many_lines fails on `design_grid` (fixed by afe326b8 on local branch fix/docket-pos-grid-lint). The test also clicks "Pick Bars", which 318 renamed to "Pick B".

## Touches
The design grid's loaded-picture preview (questions/design/view/grid.rs) on the far tab, and that test.

## Leaves alone
The Lettered look the owner picked; local-tab behaviour.

## How to check
`far_named_grid` passes at 658 and 1198 with the real click path (no test-only workaround); the full gate passes.

## Risk or cost
Small; the far tab's picture viewer is broken on the installed tip until this merges.

## Visual change
No

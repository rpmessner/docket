---
id: docket-lqi.29
title: "Mac Retina: check rows, Answered count and toggle tooltip look unfinished"
type: bug
status: closed
priority: 2
parent: docket-lqi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 321."
---

## For you
On a Mac at Retina scale, the Pull requests card and the Decisions toggle look finished in both light and dark: check rows have one consistent background with "View run" inside it, the Answered count looks like the other tab counts, and the toggle's tooltip doesn't cover the button it describes.

## Why now
Native Retina screenshots from work_mac (2026-12-17, docket-lqi.18; kept private, not in the repo) show, at 2x:
- Dark: each failed check row's background stops before "View run", which sits in a separate darker cell reaching past the row's rounded right end. Light: the check rows have no background at all. The two themes disagree.
- The Answered tab shows its count as "(82)" in plain text while every other tab uses a count pill.
- Hovering the Decisions toggle shows "Hide decisions" over the toggle itself, hiding it.
- The Board's No epic row: the Blocked "0" cell has a tile in dark but none in light.
Text and icons are sharp at 2x; nothing else is clipped.

## Touches
Pull request check rows, the Answered tab count, the decisions toggle tooltip placement, and the Board's lane count tiles, in both themes. Mockups first.

## Leaves alone
What the rows say and do.

## How to check
Offscreen captures at 1x and 2x, light and dark, at 658 and 1198 of a failing pull request with two checks, the Answered tab with a count, the toggle tooltip and a No epic row with a zero, before and after; then a native Mac screenshot from the owner.

## Risk or cost
Small, visual only.

## Visual change
Yes

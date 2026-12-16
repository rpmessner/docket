---
id: docket-l4f
title: "Top bar: project letter marks are missing with more than five projects"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-jei"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-15
closed: 2026-12-15
close_reason: "Pull request 215 merged: letter marks on shortcuts, the picker button and project menu rows; built pictures match the picked mockups pixel for pixel. Gate 0."
---

## For you
With more than five projects, the project buttons at the top right and the project picker show the same coloured letter mark in front of each name that they show with five or fewer.

## Why now
Found by the coordinator on 2026-12-15 while looking into your "seem to be missing icons" report (which turned out to be the square on a Your steps card, filed separately). Your screenshot of the top bar shows "dotfiles", "skills" and the "docket" picker with no mark. The new look draws the mark only in the layout used for five or fewer projects, which is the layout every picture you approved was rendered in. With more than five projects, as on your machine, the bar uses shortcut buttons and a picker label that were never given the mark, so the real window does not match the pictures. You did not ask for this; park it if you prefer the bar as it is.

## Touches
- The shortcut buttons for other projects in the top bar (more than five projects)
- The picker button showing the current project, in both layouts
- The rows of the project picker's menu, if they lack the mark too

## Leaves alone
- Which projects get a shortcut, their order and their counts
- The five-or-fewer layout's project buttons, which already have the mark
- What the buttons and the picker do

## How to check
With six or more projects at 658 and 1198: every project name in the top bar and in the picker has its letter mark, names still shorten rather than overflow, and the number of shortcuts that fit is stated.

## Risk or cost
Each mark takes about 27 px, so one fewer shortcut may fit in a narrow window.

## Visual change
Yes

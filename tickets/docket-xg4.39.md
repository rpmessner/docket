---
id: docket-xg4.39
title: "Machine tabs: an icon with a tooltip instead of the word Unreachable"
type: task
status: closed
priority: 3
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-20
closed: 2026-12-23
close_reason: "merged #550 as 194c5a64707cc78c4f5c50874a58696ecc92d5cd"
stage: "end"
---

## For you
An offline machine's tab shows a small icon on the tab, and the word 'Unreachable' appears in a tooltip when you hover it, so the tab strip no longer overflows.

## Why now
Owner request, 2026-12-20, relayed by docket-chat. The machine tabs draw 'Unreachable' as always-visible text after the name, and the strip is capped at 240 px, so the text overflows it.

## Touches
The offline state of a machine tab in the window's Machines tabs: the icon, its placement on or in the tab, and the hover tooltip.

## Leaves alone
The accessible label stays '{name} Unreachable'. Reachable tabs and how reachability is decided don't change.

## How to check
A design round pictures the options at 1198 dark and 658 light, with one and with several offline machines, plus the tooltip shown. You pick, then the build matches the picture. The tab strip doesn't overflow at 240 px, and screen readers still hear '{name} Unreachable'.

## Risk or cost
Small; one tab state.

## Visual change
Yes

---
id: docket-xg4.23
title: "Shared styles from the visual system spec"
type: feature
status: closed
priority: 1
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: docket-xg4.15
labels: ["design"]
created: 2026-12-17
closed: 2026-12-18
close_reason: "Merged as pull request 358."
---

## For you
Build the shared styles from the approved visual system spec (docs/specs/visual-system.md, approved in docket-q-66cc648309632b50): three button kinds with receipts as non-clickable Status pills, contrast minimums on every fill and control edge, a shape or word beside every status colour, two count forms, "pictures" everywhere and one ticket-ID style. Mockups first: the shared-style change and the Blocked/Ready shapes come to the owner as pictures.

## Why now
Spec docket-xg4.15 approved; the other critique tickets build on these styles.

## Touches
The window's shared control, pill, count and ID helpers, the theme's contrast rules and every screen that uses them.

## Leaves alone
Layout, behaviour and what is clickable; the other docket-xg4 fixes.

## How to check
The spec's acceptance checks: helper and focus tests, contrast tests across default, light and low-contrast themes, greyscale captures of List, Board, Graph and All projects, no "screenshots" or stray count format left.

## Risk or cost
Touches every screen; one change with before and after pictures of each.

## Visual change
Yes

## Notes
- 2026-12-17 docket: Backlog: Deferred by request

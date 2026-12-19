---
id: docket-xg4.15
title: "Spec: one visual system for buttons, contrast, colour-blind cues, counts and IDs"
type: decision
status: closed
priority: 2
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-17
closed: 2026-12-17
close_reason: "Spec approved (docket-q-66cc648309632b50); build filed as docket-xg4.23 (Backlog, needs Go). Spec text on branch spec/docket-xg4.15-visual-system, lands with that build."
---

## For you
Needs /tight-spec before building. Neon critique F11, F13, F14, F19 in notes/2026-12-17-audit-neon-design-critique.md: Buttons come in several unrelated styles (PR card actions, reader footer, the inverted pane toggle); muted text, input borders and active tabs are low contrast; List dots, Graph edges and All projects PR bars rely on colour alone; counts use seven formats and ticket IDs four styles, and the same thing is called screenshots and pictures.

## Why now
Owner triage of the Neon critique (docket-q-b562fea128b5d79a) sent this to a tight spec.

## Touches
The whole window: shared button, chip, count and ID styles and the theme colours.

## Leaves alone
Everything outside the touched area; the straightforward fixes ticketed as other docket-xg4 children.

## How to check
A tight spec exists and the owner approved it; build tickets are filed from it.

## Risk or cost
Product decision; visual changes go through mockups.

## Visual change
Yes

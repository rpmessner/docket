---
id: docket-xg4.51
title: "Footer epic coordinator button shrinks the epic name to an ellipsis at 600-660 px"
type: bug
status: closed
priority: 3
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: docket-xg4.50
labels: ["design"]
created: 2026-12-24
closed: 2026-12-24
close_reason: "merged #586 as b1a9ce2f77a39addf092f7740dfa4205fadd220f"
stage: "end"
---

## For you
At every window width the footer's epic coordinator button says something readable. Today, between about 600 and 660 px, it reads "Focus … coordinator" or "Focus Atl… coordinator" (with doubled spaces).

## Why now
Found by the docket-xg4.50 design round (2026-12-23), which swept the footer at widths 240-1198 px. It's the only footer control that shrinks its words to an ellipsis. Below the narrow breakpoint the title is already replaced by the word "epic" ("Focus epic coordinator"), with the full title in the tooltip. The round sketched carrying that rule up to where the title no longer fits. Its pictures are pinned at `pr-assets` cfaaf36e: `docket-xg4.50/focus-600-dark`, `focus-620-dark`, `focus-658-light` and `start-658-light`, each with `before.png` and `epic-word.png` (see `builds/docket-xg4.50/report.md`).

## Touches
The footer's coordinator button label in `crates/docket-window` (its width rule and the narrow-window "epic" fallback).

## Leaves alone
What the button does, and the other footer controls.

## How to check
- At 600, 620, 640 and 660 px, the epic button shows its full title or the word "epic", never an ellipsis or doubled spaces.
- The tooltip still holds the full epic title.
- A render test covers 600-660 px.

## Risk or cost
Small; one label rule.

## Visual change
Yes

---
id: docket-nwi.6
title: "Which per-ticket scores Jev produces and how they're stored"
type: decision
status: closed
priority: 2
parent: docket-nwi
blocked_by: ["docket-nwi.2"]
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:grilling"]
created: 2026-12-18
closed: 2026-12-18
close_reason: "Jev picks the model and a size bucket at Go; scores are stored with the pinned model ID; override wins; medium default; opt-in projects only; size is a late tie-break."
---

## For you
Decide which per-ticket scores Jev produces and how they're stored.

## Why now
A decision on the build-slot map (docket-nwi).

## Touches
Nothing: this ticket records a decision.

## Leaves alone
Code. Decisions only.

## How to check
The answer is noted here and summarised on the map.

## Risk or cost
One session.

## Visual change
No

## Details

### Question
Given docket-nwi.2's findings: which fuzzy inputs Jev scores per ticket (expected build size or duration, model needed, how much it unblocks in prose terms), when (at Go, at re-Go, on ticket edit), where docket records the scores so ranking is replayable, how the owner or coordinator overrides a score, what the rule does with a missing score, and which projects may send ticket text to Jev (work_mac excluded unless the owner says otherwise).

## Notes
- 2026-12-18 user: Owner answer (docket-q-5d36c9d4ba5c6a3d): yes to all six. 1) Jev scores two things as Choices: the model the ticket needs (Haiku, Sonnet or Opus) and its size bucket (small, medium or large, described). Unblock value is counted in code from dependency and hold edges. 2) It scores once at Go, and again if the body changes before the ticket starts; never at slot time. 3) Scores live on the ticket record (model pick, size, confidence, pinned Jev model ID, time). Ranking reads only them, so it can be replayed. A coordinator override with a reason always wins. 4) Below confidence 0.55, or with no score, the ticket counts as medium on the default builder. 5) Only docket, skills and dotfiles send text, each opting in with one setting; nothing from work_mac. The TypeSafe key is an owner step. 6) Size is a tie-break after the approved tiers and priority, smaller first, then time since Go.

---
id: docket-p9m.19
title: "Don't run builds that edit the same files side by side"
type: epic
status: closed
priority: 2
parent: docket-p9m
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-27
close_reason: "Pilot stopped by the owner after the score-only week (docket-q-d6d218323a8a555d): the merges saved didn't justify tasks blocking other tasks. Enforcement never turned on; score-only telemetry and the report script stay. README: nothing changed for a reader."
stage: "close-out"
---

## For you
Builds that edit the same files stop running side by side, so a merge no longer sends the other open pull requests back for conflicts.

## Why now
On 2026-12-19 seven open skills pull requests (sk-czw, sk-xr6.14, sk-0kq.8, sk-cez, sk-1fi, sk-e7g, sk-tyn) and three docket ones (docket-bzn, docket-p9m.15, docket-m5x) were all conflicting at once. Most touch the same few files (dispatch launch.py, closeout.md, the builder worker, docket's pull verdict code). Each merge moved main, the rest conflicted again, builds resolved and reported, and the coordinator re-resolved by hand while the next merge landed. docket-p9m.7 measured 26 conflict send-backs in docket in one week. The merge strategy keeps approval over clean tip merges, but nothing stops the conflicts from starting.

## Touches
Planning only: a short spec with two parts, per the owner:

> we probably should adjust the strat based on evidence, or incorporate some kind of collision determination

1. Evidence: mine the send-back history (docket pull sent-back), merged pull requests and their conflicting files across docket, skills and dotfiles to find which files and areas collide, and how often. Adjust the strategy from that (for example split hot files, or merge in a set order) rather than guessing.
2. Collision determination: before a slot is granted, predict overlap between the ticket and the builds and open pull requests already running (the brief's Touches list, files changed on open branches, or history from part 1). Decide what happens on a predicted collision: wait, run after the other, or merge the first as soon as it is approved.

## Leaves alone
The approved merge-strategy decisions (method, carried approval, merge order). Code until the spec is approved.

## How to check
A spec you approve. Then, during a live week, conflict send-backs per merged pull request drop compared with docket-p9m.7's baseline (26 in a week; 68% of merges needed a tip merge).

## Risk or cost
Fewer builds may run at once when work clusters on hot files. Design time only until approved.

## Visual change
No

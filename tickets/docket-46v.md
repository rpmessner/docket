---
id: docket-46v
title: "Docket's coordinator guide says only what is special about docket"
type: chore
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-28
closed: 2026-12-28
close_reason: "Merged in #669: coordinator guide keeps only what is special about docket"
---

## For you
Docket's coordinator guide says only what is special about docket. It stops telling agents to run deleted scripts.

## How to check
`docs/coordinator.md` names no deleted script or missing guide, and repeats nothing the shared coordinator guide already says. Every command left in it exists.

## Visual change
No

## Details
The guide is about 2,700 words, and much of it describes `launch.py`, `closeout.py` and `loop.md`. The shared guide (skills `dispatch`) now covers starting, finishing and merging builds in about 500 words.

- [ ] Delete everything the shared guide covers and everything about the deleted scripts, including the dated incident notes.
- [ ] Keep only what is special to docket and still true: work and release branches, the public `pr-assets` rule, installing and relaunching the owner's window safely, and Mac pictures.
- [ ] `AGENTS.md`, State machines: say when to use one (complicated flows only, matching `~/dev/AGENTS.md`), not just how.
- [ ] Deal with the uncommitted edit to `docs/coordinator.md` in the main checkout as part of this.

Existing state machines stay as they are. Add no new rules.

## Notes

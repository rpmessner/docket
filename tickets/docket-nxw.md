---
id: docket-nxw
title: "One filter control and one left gutter across Board, List, Graph, Backlog and Answered"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-akf"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "All grouped views share a 16 px left gutter; Answered filters use the shared outlined pill with owner-facing labels and a match count; Board, List and Graph already used the shared control; gate exits 0. Open: the label No merges goes to the docket-akf.1 wording table."
---

## Why
Critique point 11. Three filter idioms: outlined pills (List, Graph), plain buttons (Board "Blocked only / Show Done"), underlined tabs that are really filters (Answered "No merges (24) Choice Confirm Text Merge All", which also exposes the internal question kinds). Backlog group headers sit 16 px from the edge; Board headers at 32 px.

## What
One filter control used everywhere; Answered filters in the owner's words; one gutter.

## Acceptance
- [ ] The same control filters every view
- [ ] Answered does not show internal kind names
- [ ] Headers align across views; captures at both widths

Source: the outside design critique of 2026-12-14 (a subagent playing a blunt product designer, read-only, from the spec, README, window code and about 20 captures of made-up data). Each claim below was "seen in a capture" or "read in code" by the reviewer; re-check it against the current window before building, since several pull requests have merged since.

## Notes
- 2026-12-14 docket: Backlog: Deferred by request

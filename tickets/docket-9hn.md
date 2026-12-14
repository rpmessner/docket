---
id: docket-9hn
title: "Labels that describe the implementation: \"Parked date unknown\", unused Timeline legend marks, the stalled reason"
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
close_reason: "Undated Backlog rows no longer say Parked date unknown; the Timeline legend lists only the marks drawn in view; a stalled ticket reads Nothing is working on this in the window and CLI (JSON why text only, kinds unchanged); gate exits 0. Open: nothing."
---

## Why
Critique points 10 and 12. "Parked date unknown" repeats on every Backlog row. The Timeline legend lists "Last commit" and "Status since" marks that no row shows. The stalled reason reads "no build, open question, owner step, hold or pull request", which reads as a list of what the ticket has (`crates/docket-core/src/stalled.rs`). ("no limit configured" from the same point is fixed by docket-0dt and docket-8oi.)

## What
Say what the owner can do or say nothing: drop "unknown" fillers, show only legend marks that appear, and say "Nothing is working on this" for a stalled ticket. The stalled reason string may be read by the skills repo: check before changing the JSON, change the window text freely.

## Acceptance
- [ ] No row shows a field only to say it is unknown
- [ ] The legend matches what is drawn
- [ ] The stalled sentence reads as a state; JSON consumers checked

Source: the outside design critique of 2026-12-14 (a subagent playing a blunt product designer, read-only, from the spec, README, window code and about 20 captures of made-up data). Each claim below was "seen in a capture" or "read in code" by the reviewer; re-check it against the current window before building, since several pull requests have merged since.

## Notes
- 2026-12-14 docket: Backlog: Deferred by request

---
id: docket-vbd
title: "docket stalled counts a Backlog blocker as stalled while an open owner ask already asks for its Go"
type: bug
status: closed
priority: 1
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-26
closed: 2026-12-26
close_reason: "Merged in PR #616: docket stalled counts a cross-repo Backlog blocker named by an open owner ask as waiting on that ask; same-repo case and the window follow in docket-075"
stage: "end"
---

## For you
A Go ticket that waits on a Backlog ticket in another repo shows as waiting on you, not stalled, when an open owner step or question already asks for that ticket's Go. Coordinators stop getting blocked on every turn for something only you can do.

## Why now
Reported by the dotfiles coordinator (t803) on 2026-12-26. dot-uef.6 to .9 have Go and are blocked by skills sk-ax0.1 to .4, which are in Backlog. Skills' owner step sk-s-75f067ee50574496 (on sk-hcd, evidence sk-ax0) already asks for Go on them. Still, `docket stalled --json` in ~/dev/dotfiles gives `{"kind":"stalled","root":"sk-ax0.1","why":"blocked by sk-ax0.1, which is in Backlog"}`, and `docket hold dot-uef.6 --waits-on sk-s-75f067ee50574496` is refused with 'hold requires a ready approved ticket'. Nothing a coordinator can do accounts for it, so the dotfiles Stop hook blocks every turn.

## How to check
A test: a Go ticket blocked by a Backlog ticket in another repo, with an open owner step or question whose ticket or evidence names the root or the root's epic, is accounted as waiting on the owner (naming the ask), not stalled. With no such ask it stays stalled, as today. A closed or answered ask doesn't count.

## Visual change
No

## Notes
- 2026-12-26 docket: Backlog: Created without an approved epic

---
id: docket-2cn
title: "Type has no hierarchy: muted text is nearly as bright as titles, and every title is link blue"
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
close_reason: "Secondary text is derived from the palette to read as secondary (4.5:1 floor on window and card, tested for fallback, dark, light and low-contrast palettes); closed has its own tone; titles in Go, Backlog and Answered are primary text with hover underline; inert labels are no longer blue; gate exits 0. Open: only three palettes were rendered."
---

## Why
Critique point 9, still true in code on 2026-12-14: `crates/docket-window/src/theme.rs` has foreground `#cdd6f4` and muted `#bac2de`, and accent and "closed" are the same blue. Every title in Go and Backlog is link blue, so nothing is primary.

## What
A muted colour that is visibly quieter (and still readable: check contrast); blue reserved for the thing you can act on. The theme follows the desktop palette, so decide per role, not per hex value.

## Acceptance
- [ ] Muted text is clearly secondary and meets contrast for body text
- [ ] Blue marks actions and links only; "closed" has its own treatment
- [ ] Before and after captures of Board, Go and Backlog at both widths, light and dark

Source: the outside design critique of 2026-12-14 (a subagent playing a blunt product designer, read-only, from the spec, README, window code and about 20 captures of made-up data). Each claim below was "seen in a capture" or "read in code" by the reviewer; re-check it against the current window before building, since several pull requests have merged since.

## Notes
- 2026-12-14 docket: Backlog: Deferred by request

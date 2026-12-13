---
id: docket-dnc.7
title: "Window: shell and Dashboard"
type: task
status: closed
priority: 2
parent: docket-dnc
blocked_by: ["docket-dnc.5"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "merged in PR #19: window shell and Dashboard; captured live on the real config; gate passes; Ryan's first look led to the board decision (docket-dnc.18)"
---

## What to build
`docket ui` on GPUI (decisions 22, 26, 27; probe on branch probe/gpui-window): repo switcher from the user config file, bottom bar switching Dashboard, Graph and Questions (the last two as placeholders), the Dashboard as in the accepted prototype, Omarchy theme with a built-in dark fallback, file watching with redraw within one second, Herdr state on a slow poll only while visible. Screen and drawer state as a transition table tested without a window.

## Acceptance
- [ ] States and copy from the spec's table: loading (only past 200 ms), no repos configured, a repo fails to read, nothing building, nothing ready, nothing blocked
- [ ] A ticket file edited on disk shows changed within one second
- [ ] Idle with nothing changing: under 1% of one core over a minute; memory measured and reported
- [ ] Ryan checks the Dashboard against the prototype on the real dotfiles and skills repos

Spec: docs/specs/docket.md (approved 2026-12-12). Design pack: docs/specs/docket.design.md.

## Notes
- 2026-12-13 user: 2026-12-12 Ryan: the window's screen and drawer state are declared with docket-fsm. State machines use the in-house docket-fsm crate (spec decision 5a; research: notes/2026-12-12-research-rust-state-machine-library.md).

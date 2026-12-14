---
id: docket-lqi
title: "The docket window runs on macOS"
type: epic
status: deferred
priority: 3
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: null
close_reason: null
---

Owner request 2026-12-13: plan getting everything working on macOS, and keep it parked until there is a Mac to run it on. The spec currently lists macOS builds of the window as a non-goal (docs/specs/docket.md); starting this epic means changing that line.

Parked: nothing here is built or verified until the owner can run it on macOS.

## What it will need (to be specced when unparked)
- Build and run: the window crate and its dependencies on macOS; packaging and how it is launched.
- docket-platform: its Linux pieces (desktop, notifications, file watch, window control) each need a macOS counterpart behind the same boundary.
- Herdr: whether hc and the app run there, since coordinator routing, live builds and wake-ups read Herdr. The window must still work without it.
- Paths: config, state and runtime folders follow macOS conventions or stay XDG; decide once.
- Input: Command-key equivalents for the keyboard shortcuts; trackpad two-finger swipe for back and forward (the navigation history of docket-dnc.37.15), using the system gesture so it respects the user's setting; pinch and scroll in the Graph; natural scrolling.
- Look: fonts, title bar and window controls, light and dark appearance, retina captures.
- Notifications through the system's notification centre.
- Workspace placement rules used by builds (silent scratch windows) have no direct equivalent: decide how captures are taken there.
- CI: a macOS build job, and what can be tested without a display.
- dotfiles: installing docket on macOS (task docket:install) and the pruning epic dot-6el's macOS findings.

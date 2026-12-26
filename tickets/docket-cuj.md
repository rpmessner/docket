---
id: docket-cuj
title: "Projects menu loses its order arrows and type button while a hidden project has builds running"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-ism","docket-nwi.19"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-25
closed: 2026-12-25
close_reason: "Merged in #609: the running-count menu keeps its order arrows, places and type button"
stage: "end"
---

## For you
The Projects menu always has its order arrows and project type buttons, also while a hidden project has builds running.

## Why now
Since pull request 600 (docket-ism, merged 2026-12-25), the Projects button opens a shorter version of the menu whenever a project without a visible tab has builds running. That version has no place numbers, no arrows and no type button, so during busy times you can't change project order. It looks as if they were removed.

## Touches
- The menu that the Projects button opens while hidden projects have running builds: place numbers, arrows and the type button come back beside the "N running" label

## Leaves alone
- The running count on the Projects button and the "N running" labels
- The shorter list behind "+N more need you"
- How project order decides which builds start first

## How to check
Start a build in a project whose tab is hidden, so the button reads "Projects · N running". Click it: every project that isn't parked has its place number, arrows and type button. Move one up, and its number changes.

## Risk or cost
Hidden running projects are listed first today, but the arrows need the list in saved order. The two can't both hold, so the pictures must show how they combine. Recommended: keep saved order and rely on the "N running" label.

## Visual change
Yes

## Details
Cause: in `crates/docket-window/src/view/picker.rs`, `project_menu` shows the arrows and type button only when `menu.first` is empty. `open_running_picker` now fills `first` with the hidden running projects. That condition was written for the "+N more need you" list.

- [ ] A test opens the menu from the Projects button with a hidden running project and finds the arrows, place numbers and type button
- [ ] Clicking the footer's running count keeps its own approved behavior, or the pictures show the change
- [ ] Fits in narrow and wide windows, with the running label, arrows, type, Park and Pin on one row

## Notes
- 2026-12-25 docket: Backlog: Deferred by request

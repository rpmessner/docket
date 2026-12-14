---
id: docket-r1l
title: "Launcher entry: docket appears in the Omarchy app menu and can be reopened from it"
type: task
status: in_progress
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: null
close_reason: null
---

## Why
Owner, 2026-12-14: there is no menu item to launch docket; after the window was closed he could not get it back without a terminal.

## What to build
A desktop entry (name, icon, `docket ui` started from the home folder) installed with docket on Linux so the app launcher lists it, and a note in the README. Decide whether the entry is written by an install command in docket or lives in dotfiles; a second launch while a window is open should bring that window forward rather than open another.

## Acceptance
- [ ] After install, docket is in the Omarchy app launcher and starts the window from there
- [ ] Launching it while a window is open does not create a second window (or the report says why two are wanted)
- [ ] README says how to open the window

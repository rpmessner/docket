---
id: docket-uba.17.8
title: "Installing docket clears old automatic update schedules"
type: task
status: closed
priority: 2
parent: docket-uba.17
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-30
closed: 2026-12-31
close_reason: "Merged to main in PR #721; the run had stopped after the merge"
---

## For you
Machines that signed up for automatic docket updates stop checking, and the normal docket install does the cleanup.

## Why now
Your work Mac is still signed up and its updates have been failing. If the code went first, its schedule would keep running something that no longer exists.

## Touches
- The normal docket install removes the update schedule and sign-up it finds on that machine, on macOS and Linux.
- Remove the way to sign up again.

## Leaves alone
- The installed docket, its settings and your projects on that machine.
- The Relaunch to update button after a normal install.

## How to check
- In a scratch home folder with a signed-up machine, run the install. The schedule and sign-up are gone and docket opens.
- Run it again and nothing changes.
- Run it on a machine that never signed up and nothing changes.
- If the schedule cannot be removed, the install says so and still installs docket.

## Risk or cost
Small. No agent changes anything on the work Mac: it is cleaned up when the owner next runs their sync there.

## Visual change
No

## Details
Use the existing withdraw path; do not add a new script. First confirm that the dotfiles sync really does run this install on macOS, and report it if not. Design: docs/specs/window-frame.md. The owner picked this layout from three clickable mockups and approved the final mockup in chat on 2026-12-30, so do not file a design question.

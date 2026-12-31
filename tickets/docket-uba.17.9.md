---
id: docket-uba.17.9
title: "Delete check-ins and automatic updates"
type: chore
status: deferred
priority: 2
parent: docket-uba.17
blocked_by: ["docket-uba.17.5","docket-uba.17.8"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-30
closed: null
close_reason: null
---

## For you
Check-ins and automatic updates are gone from docket completely.

## Why now
The only machine using them has been failing, and the dotfiles sync already installs docket.

## Touches
- Delete the check-in records, commands, messages between machines, the updater, sign-up and schedule code, their tests and docs.
- Delete the saved check-in file on this machine.
- Rewrite the README's part about other machines: run the dotfiles sync there.

## Leaves alone
- Normal install, and the Relaunch to update button after it.
- Removing a leftover schedule during install, until the work Mac has been cleaned up.

## How to check
- A search for check-in, enroll and updater finds nothing left in use apart from that cleanup.
- Install from scratch on Linux and through docket's own Mac checks. The window opens.
- Install a newer docket while a window is open. Relaunch to update appears and works.

## Risk or cost
Medium. Install and update share code, so a normal install has to be proven on both systems.

## Visual change
No

## Details
Design: docs/specs/window-frame.md. The owner picked this layout from three clickable mockups and approved the final mockup in chat on 2026-12-30, so do not file a design question.

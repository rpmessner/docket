---
id: docket-khr
title: "Machine strip: a plus button adds another machine"
type: feature
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-15
closed: 2026-12-15
close_reason: "A plus button after the machines opens an inline row (name, SSH address); docket asks Herdr to add it, re-reads Herdr's list and confirms only a connected match; failures keep the entries with Herdr's reason. Gate 0. Not tried against a real Herdr."
---

## For you
A plus button at the end of the machine strip adds another machine from the window: you give its name and address, docket checks it can reach it, and it appears in the strip.

## Why now
You asked on 2026-12-15: "we should have like a plus button to add a new remote machine in the ui next to the list of remotes". Today a machine is added outside the window, and the far ticket views that just merged make a second machine worth having.

## Touches
- The machine strip: a plus button after the last machine
- A small form: name, address, a connection check with a plain result, Add and Cancel
- Where the list of machines is stored (the build first establishes whether that is docket's or Herdr's, and adds through the owner of the list)

## Leaves alone
- What a machine shows once added
- Removing or renaming a machine (separate, if you want it)
- Setting up docket on the other machine itself

## How to check
Click plus, enter a reachable machine: it appears in the strip and shows its projects. Enter an unreachable address: the form says it could not connect and adds nothing.

## Risk or cost
The window gains a place that takes a machine address and connects to it; it must not store credentials, and a wrong address must fail quickly without freezing the window.

## Visual change
Yes

## Notes
- 2026-12-15 docket: Backlog: Deferred by request

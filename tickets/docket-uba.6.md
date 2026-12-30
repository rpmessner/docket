---
id: docket-uba.6
title: "Window start after #705 grants slots to closed tickets"
type: bug
status: closed
priority: 2
parent: docket-uba
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-29
closed: 2026-12-29
close_reason: "Merged in #707"
---

## For you
Docket stops sending 'Slot granted' for tickets that are already closed.

## How to check
A new test fails first, then passes: a ticket closed in the main checkout's working tree, but still open with Go in its committed copy, gets no grant on window start or on any slot reading. .agents/skills/verify-slots/verify-slots.sh passes.

## Visual change
No

## What happened
At 03:56:15Z, seconds after the owner's window was restarted on main f0a9e26d (#705), one slot reading saw six skills tickets as startable with their old Go: sk-ax0.10 and .11 (resume) and sk-ax0.2 to .5 (new). It granted all six, and docket posted 'Slot granted' notices to the skills coordinator. The next reading, 2 seconds later, recorded them as left. All six are closed in the skills main checkout's working tree, but the closes aren't committed yet, so origin/main and worktrees still show them open with Go. The skills build in a worktree since 03:51Z produced only collision events, and the 9424b46b window start at about 03:43Z granted nothing. So the first slot reading of the f0a9e26d window probably reads ticket state from committed or branch files instead of the main checkout's working tree.

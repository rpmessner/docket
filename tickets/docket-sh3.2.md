---
id: docket-sh3.2
title: "Desktop: Herdr and every agent session run as the agent user; the window reads its socket"
type: task
status: closed
priority: 2
parent: docket-sh3
blocked_by: ["docket-sh3.1","docket-sh3.7"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-19
close_reason: "out of scope: owner parked signed far approval 2026-12-19 (via docket-chat): 'I don't think I really need to be able to actually say merge from them, I can always just go to the gh console and merge there from any machine, all I really need is a link to it.' Replaced by docket-ocg. Agent user and agent GitHub account kept."
---

## For you
Herdr (serve, hold and every terminal), coordinators, builds and chats run as agent. The owner window still shows builds, terminals and questions, reading the agent user Herdr socket; agents still reach the owner with hc send. Spec: docs/specs/rule-1.md on spec/docket-sh3-rule-1 (approved, docket-q-522a3ac0a7ecd1d7).
## Why now
Owner approved the rule 1 spec for docket-sh3; this is one step in its order.
## Touches
How Herdr starts (systemd units), hc socket access for the owner window, launch scripts in skills and dotfiles (asked first). Running builds are never moved mid-run.
## Leaves alone
The approval protocol; my_mac.
## How to check
The window shows live builds as today; an agent session cannot use the owner session bus, input injection, hyprctl dispatch or ptrace on owner processes.
## Risk or cost
High: every build and coordinator moves.
## Visual change
No

---
id: docket-tn7
title: "'Chat about this': open a briefed chat for one ticket in its repo's space"
type: feature
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-fk5","docket-qe3"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-16
closed: 2026-12-17
close_reason: "Merged as pull request 299 after the owner's Approve; installed and relaunched on the desktop at 4f201419."
---

## For you
A "Chat about this" action on a ticket (and on things that point at one: a question, a step, a pull request, a footer error) opens a new agent chat in that repo's Herdr space, on the machine that runs the repo. The chat starts already briefed on just that item: the ticket, its notes, linked questions, steps, pull requests and build documents. You can talk it through there without the repo's main chat filling up with one issue.

## Why now
In the 2026-12-16 owner chat, several separate issues went through one general chat one after another: the Mac setup state, a clipped tab, approvals not syncing across machines, and the broken Start coordinator (docket-fk5). Each needed context rebuilt by hand, and the chat had to work out which machine and repo each one belonged to.

## Touches
A window action on ticket-shaped items. A launcher entry (likely beside coordinator-start in skills dispatch) that starts a briefed chat in the right space and focuses it. A role and label for an issue chat: today chat.md allows exactly one owner-chat per repo with no ticket label, so an issue chat needs its own role (for example `role=issue-chat` plus `ticket=<id>`) and its own write rules (probably: notes and questions on its ticket, new tickets with the owner's quote, no launches or holds). Reuse: pressing it again for the same ticket focuses the existing chat instead of starting a second. On another machine's project it goes through the reviewed remote start path that docket-qe3 adds.

## Leaves alone
The repo's main owner chat and coordinator. Builds: an issue chat never launches, steers or interrupts one. Herdr stores no ticket state; the ticket label on the terminal is the only link (Herdr runs, docket records).

## How to check
On this PC, press Chat about this on an open ticket: a new terminal appears in that repo's space, labelled with the ticket, focused, and its first reply summarises that ticket from its records. Press it again: the same terminal is focused, not a second one. Do the same on a far project after docket-qe3: the chat starts on that machine. With Herdr down, the action explains why it can't start and changes nothing.

## Risk or cost
More live agent sessions. Chats left open need a way to retire (end when the ticket closes, or show as idle). The rules for what an issue chat may write must not overlap the coordinator's, or two sessions will edit one ticket.

## Visual change
Yes

## Notes
- 2026-12-16 user: 2026-12-17: skills side filed as sk-s2a. Docket's side must also not count a role=issue-chat terminal with ticket=<id> as a build: 'claimed, nothing running', capacity and stalled counts, and any other reader of ticket labels.
- 2026-12-16 user: 2026-12-17: docket side must exclude role=issue-chat in docket-core herdr.rs Terminal::build (like scratch=1); sk-s2a will not be used before that is installed. Folded into this build.
- 2026-12-17 user: 2026-12-17: skills sk-s2a merged (skills PR 151, merge 5a0d6ba0); coordinator-start --issue --headless --json is live. Pull request 299 no longer waits on skills; it waits on the owner's Approve at its regated head.

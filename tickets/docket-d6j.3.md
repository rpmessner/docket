---
id: docket-d6j.3
title: "Which approvals can a project set, and when does each one apply?"
type: decision
status: closed
priority: 2
parent: docket-d6j
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:grilling"]
created: 2026-12-24
closed: 2026-12-24
close_reason: "Resolved: the owner answered docket-q-6d52ee662160dc5a with \"yes to all\" on 2026-12-24; the resolution is in this ticket's notes."
---

## For you
You decide which approvals a project can turn on or off, and which kinds of change always need you.

## Why now
Part of planning full project settings (docket-d6j). Round 1 (docket-q-7cdecb79205f96d9) settled what the settings cover; this question is still open.

## Touches
Planning only: a recorded answer on this ticket.

## Leaves alone
All code, and every project's current settings.

## How to check
The owner's answer is in the notes and the map links to it.

## Risk or cost
Planning time only.

## Visual change
No

## Details
## Question
The approvals today are Go, the design pick and Approve on a pull request. Which can a project change, what can trigger one (visual change, one-way door, file paths, size), and what happens when several rules match? Locked in round 1: agents can't change settings, merges are pinned to the checked commit, and guard changes need Approve.

## Notes
- 2026-12-24 user: Resolution (docket-q-6d52ee662160dc5a, owner: "yes to all", 2026-12-24). 1) Go has three choices per project: every ticket; an epic's approval covers its tickets (default, today's rule); or bug fixes and chores start on their own. 2) Design picks: the owner always picks (default), or the agent picks and shows its choice afterwards. 3) Approve on a merge: always, only for risky changes (new), or never. 4) Risky is a checklist per project: visual changes, hard-to-undo changes such as migrations, named folders, new outside dependencies, and size over a set limit. All ticked by default except size. 5) Try it first: a visual change must be running on the owner's machine before Approve is asked for; on for Production. 6) The strictest matching rule wins; if docket can't tell whether a rule matches, it asks the owner. 7) Anyone can make one ticket stricter than its project; only the owner can make one looser. 8) Waiting never counts as approval. Existing types keep today's behavior.
- 2026-12-24 user: [instruction 2d0e4aba1307] Close docket-d6j.3 as resolved. The owner answered docket-q-6d52ee662160dc5a with "yes to all" and the resolution is in its notes. Close only this ticket. Leave docket-d6j and its other children to the owner chat, which is working through the map.
- 2026-12-24 user: [instruction 2d0e4aba1307 acting] docket-q-6d52ee662160dc5a answered "yes to all"; resolution in notes
- 2026-12-24 user: [instruction 2d0e4aba1307 done] docket show docket-d6j.3: status closed

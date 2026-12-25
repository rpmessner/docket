---
id: docket-d6j.5
title: "What happens after a merge: branches, release steps, deploy and undo"
type: decision
status: closed
priority: 2
parent: docket-d6j
blocked_by: ["docket-d6j.2"]
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:grilling"]
created: 2026-12-24
closed: 2026-12-25
close_reason: "Resolved: the owner answered docket-q-c007d6e7b74a7486 with \"yes to all\" on 2026-12-25; the resolution is in this ticket's notes."
---

## For you
You decide what a project can do after a merge, from nothing, through install or deploy, to a path from staging to production.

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
Round 1 settled that docket may run release paths, off by default, with an approval setting per step. That reverses decision 2 of docs/specs/merge-strategy.md. Open: what a release step contains, who runs it, how tags and versions work, what undo means, and how it fits the work branch settings.

## Notes
- 2026-12-25 user: Resolution (docket-q-c007d6e7b74a7486, "yes to all", 2026-12-25): 1) A project lists targets, each with a release step, a check and an undo step; one target can follow another. 2) The exact approved commit moves from target to target; hosts that deploy from a branch are still supported. 3) A target runs a fixed script docket starts, or the project host or build service; never an agent by hand. 4) Each target shows what is live, since when, and the last good version; released means the target reported the version. 5) Undo puts the last good version back, pauses automatic releases to that target and files a fix ticket. 6) A step can be marked as not undoable and then asks for approval by default. 7) Hold releases has a reason and optional end time, plus an optional safe-to-release check; undo works during a hold. 8) With targets, a ticket finishes when live on the required targets; with none, at merge. 9) Versions use the commit by default or a chosen number; tags come after the release check passes. Fixed: one release per target at a time, older never overwrites newer except by undo, a failure stops later targets.
- 2026-12-25 user: [instruction f9fcdad986d3] Close docket-d6j.5 only: the owner answered docket-q-c007d6e7b74a7486 with "yes to all" and the resolution is in this ticket notes. Leave docket-d6j.6 and .7 open until their questions are answered.
- 2026-12-25 user: [instruction f9fcdad986d3 acting] docket-q-c007d6e7b74a7486 answered "yes to all"; resolution in notes
- 2026-12-25 user: [instruction f9fcdad986d3 done] docket show docket-d6j.5: status closed

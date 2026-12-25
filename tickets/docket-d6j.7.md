---
id: docket-d6j.7
title: "Where settings are stored, how they reach other machines, and how a change takes effect"
type: decision
status: closed
priority: 2
parent: docket-d6j
blocked_by: ["docket-d6j.1"]
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:grilling"]
created: 2026-12-24
closed: 2026-12-25
close_reason: "Resolved: the owner answered docket-q-7b3cc48e77222767 with \"yes to all\" on 2026-12-25; the resolution is in this ticket's notes."
---

## For you
You decide where project settings live, so one set follows a project across machines and every change can be previewed and undone.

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
Round 1 settled one set per project with small per-machine exceptions, stricter rules at once and looser ones only for later builds, and preview, history and undo. Open: where the settings are kept so agents can't edit them yet they reach other machines, how a build records the rules it started under, and which change counts as stricter. Today types are set per machine in owner-only files (skills docs/specs/merge-types.md, decision 5).

## Notes
- 2026-12-25 user: Resolution (docket-q-7b3cc48e77222767, "yes to all", 2026-12-25): 1) Settings live in a small private repo that docket writes on save, giving sync, history and undo. 2) Agents cannot write to it; the existing settings guard is extended, and saves come only from the window or the owner command. 3) Each machine keeps a small local exceptions file; projects that exist only on the work Mac keep all settings there. 4) When a build starts docket saves a copy of its rules where agents cannot edit it; at merge the stricter of those and the current rules applies. 5) Every setting has a stricter direction; unclear changes count as looser and wait for later builds. 6) Missing, unreadable or unfetched settings fall back to the last good copy, else Approve on everything, shown on screen. 7) A template change reaches untouched settings after a preview; changed settings stay. 8) Each save previews real effects; a restore is saved as a new change.
- 2026-12-25 user: [instruction e161d543a231] Close docket-d6j.7 only: the owner answered docket-q-7b3cc48e77222767 with "yes to all" and the resolution is in this ticket notes. docket-d6j.8 (settings screen mockups) is worked in this map session, not as a build.
- 2026-12-25 user: [instruction e161d543a231 acting] docket-q-7b3cc48e77222767 answered "yes to all"; resolution in notes
- 2026-12-25 user: [instruction e161d543a231 done] docket show docket-d6j.7: status closed

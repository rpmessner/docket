---
id: docket-d6j.6
title: "Which checks, public repo rules and notices can a project set?"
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
close_reason: "Resolved: the owner answered docket-q-a8a0e87e76db053e with \"yes to all\" on 2026-12-25; the resolution is in this ticket's notes."
---

## For you
You decide which checks must pass, what a public repo must never show, and what interrupts you.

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
Open: which checks block and which only warn, which machine runs each, the rules for names and screenshots in a public repo, and which events interrupt the owner, go to the Inbox or are only logged.

## Notes
- 2026-12-25 user: Resolution (docket-q-a8a0e87e76db053e, "yes to all", 2026-12-25): 1) Checks are listed in settings and docket refuses a pull request that did not run them. 2) A check runs always or only when certain files change. 3) Each check is must-pass or warn-only; a must-pass check that did not run blocks, a warn-only one shows as not checked. 4) A check can name its machine and the result records where it ran. 5) Owner-only emergency override: one named check, once, one exact commit, with a recorded reason. 6) Public projects have a private list of names and words that stops the pull request on a match; pictures still need a look in review. 7) Notices have three levels: interrupt (failed release, undo, blocking decision), Inbox (merges made without Approve), log only (the rest). 8) Cleanup time per project for finished work folders and old versions, 14 days by default; unmerged work, records, and current and last good versions are always kept.
- 2026-12-25 user: [instruction 34f2db03f230] Close docket-d6j.6 only: the owner answered docket-q-a8a0e87e76db053e with "yes to all" and the resolution is in this ticket notes. Leave docket-d6j.7 open until its question is answered.
- 2026-12-25 user: [instruction 34f2db03f230 acting] docket-q-a8a0e87e76db053e answered "yes to all"; resolution in notes
- 2026-12-25 user: [instruction 34f2db03f230 done] docket show docket-d6j.6: status closed

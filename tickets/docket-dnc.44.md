---
id: docket-dnc.44
title: "Hand docket to its own coordinator: write the routines down, then retire the first session"
type: task
status: open
priority: 2
parent: docket-dnc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: null
close_reason: null
---

## Why
Owner decision docket-q-1a6a257c7fcabb13 (2026-12-14): start a new global coordinator from the window and a docket coordinator from the docket repo; the session that has coordinated docket so far (t1) hands over and retires. The routines that session follows exist only in its conversation.

## What to do
- Write into the repo (AGENTS.md or a coordinator section it links) what a docket coordinator must know and cannot derive from the code: the integration branch and how builds stack on it; the close-out routine (gate, protected-file check, captures to the assets branch, never the owner's window); the merge routine after an approval; reinstalling docket and relaunching the owner's window on its workspace after a merge; the guard rules that have bitten (single-command pushes and merges, no file-writing shell scripts); where the loop record lives. No private data, no personal name, no paths outside the repo's own conventions (the repo is public).
- List what is open at handover: running builds with terminals and worktrees, queued tickets and what each waits on, open pull requests, open questions and steps.
- Handover: after docket-dnc.43 and the launcher half (skills sk-yu2) are installed, the owner starts both new coordinators from the window; the old session sends the open list to the new docket coordinator, confirms it answered, and stops acting.

## Acceptance
- [ ] A new session started in the docket repo with only the repo's files can close out and merge a build without asking the old one
- [ ] The open list was received and acknowledged by the new docket coordinator
- [ ] The old session is no longer labelled or addressed as any coordinator, and config no longer names it (owner step)

## Blocked by
docket-dnc.43 for the handover itself; the writing can start now.

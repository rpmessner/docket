---
id: docket-dnc.44
title: "Hand docket to its own coordinator: write the routines down, then retire the first session"
type: task
status: closed
priority: 2
parent: docket-dnc
blocked_by: ["docket-dnc.43"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Handover done: t1fx closed out and merged pull request 111 from docs/coordinator.md alone; open list acknowledged; t1 ended and config no longer names it. Leftover deprecated [coordinators] table is the owner to remove."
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

## Notes
- 2026-12-14 user: 2026-12-14: shows ready because docket-dnc.43 is closed here, but 43 is pull request 110, not merged: it waits for skills to accept the new coordinator --json shape. The handover cannot start until 110 is installed. Open list is current at builds/docket-dnc.44/handover.md.
- 2026-12-14 user: 2026-12-14: new docket coordinator t1fx (role=coordinator, started by the owner from the window; step docket-s-5991b0151e08e32b done) read builds/docket-dnc.44/handover.md and docs/coordinator.md and acknowledges the open list. Old session t1 has ended (hc: finished, killed). docket coordinator --json reports docket as own, t1fx. Took over build docket-dnc.37.10 (t1fn): new address sent. Remaining: owner removes the deprecated coordinator and [coordinators] entries from his config (owner step filed).
- 2026-12-14 user: 2026-12-14: step docket-s-cb6fedb048b236d6 done; checked: config no longer names t1 and docket coordinator --json names no t1. The [coordinators] table is still there (one deprecation warning left), so a second owner step was filed for it.
- 2026-12-14 user: 2026-12-14: owner declined the second step (cannot do: do it yourself) and asked in chat for the coordinator to edit the config; the file-write guard refused that edit, so the [coordinators] table (skills, form-engine) stays until the owner removes it. It does not name the old session. Acceptance evidence: new coordinator t1fx closed out, merged and installed pull request 111 from the repo docs alone; open list acknowledged; t1 ended, has no role label, and config no longer names it.

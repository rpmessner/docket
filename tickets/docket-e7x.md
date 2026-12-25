---
id: docket-e7x
title: "Adopt the current docket, skills and dotfiles setup on work_mac"
type: epic
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-4bo"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-24
close_reason: "All tickets closed"
---

## For you
work_mac runs the current docket, skills and dotfiles setup and keeps following the desktop's installed build, with your work-specific content kept.

## Why now
Reopened 2026-12-21: you approved docket-e7x.3 minutes after this epic closed. The enrolled Mac rejects every desktop install because installed revisions are on the work branch and not on main, so it stays on an old build while saying it is enrolled.

## Touches
The updater and enrollment scripts in this repo (scripts/updater*.py, scripts/enrollment.py, scripts/bootstrap) and what the machine tab says about a Mac that cannot follow. The forks on work_mac only through you.

## Leaves alone
Anything on work_mac itself: no agent from this machine changes it. No work repo names, paths or ticket contents in this public repo.

## How to check
Every child ticket is closed and on work_mac the installed docket reaches the desktop revision, or the machine tab says plainly why it will not.

## Risk or cost
Small per child. The updater scripts are protected files, so changes to them need your approval on the pull request.

## Visual change
No

## Details
### Why
Owner, 2026-12-14: he will install and run docket on work_mac from that end, and wants "an adoption session for the work mac to do the same kinds of things we did to retire foreman and import existing work and update the skills and dotfiles repos ... to adopt the changes we have here and keep all the work-specific stuff I have on those".

### Read on 2026-12-14 (through Herdr, nothing changed there)
- docket: installed (0.1.0), checkout on the integration branch, clean, set up for docket. The Mac docket config lists no repos.
- skills and dotfiles: forks with an `upstream` remote, on their default branches, last commits 2026-12-10 and 2026-11-20, 15 and 3 uncommitted files, old-tracker `tickets/` folders (61 and 7 files), no `docket.toml`.
- The old tracker command is still on PATH. Claude Code is installed; pi is not.

### Rules for this work
- This repo is public. No work repo names, account names, host names, paths or ticket contents from that machine go into any file, commit or pull request here. Records of the adoption itself live in the forks on that machine.
- Work-specific content in the forks is kept. Nothing there is overwritten or force-pushed; changes arrive as pull requests on the forks.
- Other repos on that machine are onboarded one at a time, each with the owner saying so.

### Proposed slices (to confirm with the owner before any ticket is approved)
1. skills fork: commit or set aside the uncommitted files, merge upstream into a branch, resolve keeping work-specific skills, pull request on the fork, relink the installed skills.
2. dotfiles fork: the same, then run its setup for hooks and config on that machine.
3. Old tracker to docket in those two forks: `docket init --adopt` on the existing `tickets/`, `docket check`, list them in the Mac docket config, verify with the remote window from here.
4. Retire the old tracker command there once no repo uses it; write down the routine for onboarding a further repo.
5. Decide how builds run there (pi is not installed).

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
- 2026-12-14 user: Owner decision 2026-12-14 (docket-q-e8fab96e6d163cc0): use the Claude Code session already running in the global-work Herdr space on work_mac to drive the adoption; the docket coordinator briefs it and reviews.
- 2026-12-14 user: Owner decision 2026-12-14 (docket-q-42f296c572c3cbc2): everything in this pass. After the skills and dotfiles forks, move every repo on work_mac that has old-tracker tickets to docket too. The privacy rule stands: none of those repos is named in this public repo; the list and the records live on that machine.
- 2026-12-14 user: Owner decision 2026-12-14 (docket-q-aad1d06336fb79db): commit the uncommitted files as they are on a branch in each fork first, so nothing is lost, then merge on top.
- 2026-12-14 user: Owner Go 2026-12-14. Brief sent to the agent session on work_mac; stage 0 (read-only inventory) started. Skills and dotfiles coordinators told.
- 2026-12-14 user: Stage 0 and stage 1 (skills fork) done by the work_mac session up to the commit: stopped at its commit guard on a test canary from upstream; owner step filed to commit, push and open the pull request on the fork. Dotfiles fork not started.
- 2026-12-14 user: From the work_mac session, 2026-12-14: (1) with Rust under asdf, plain cargo install puts the docket binary outside PATH there; it installed with --root ~/.cargo --force. (2) hc send to the desktop coordinator does not work from that machine: it has no machine entry for the desktop. (3) The window says "Could not watch files: file watching is unavailable" on macOS (expected until the watching slice).
- 2026-12-15 user: Owner decision 2026-12-15 (docket-q-954f00582d83671d, accept): foreman and tmux stay in use on work_mac and its foreman repos stay on foreman. Slices 3 to 5 above (old tracker to docket, retiring the old tracker command, how builds run there) are dropped; this replaces the 2026-12-14 decision to move every repo. Docket and Herdr run there separately, driven by the owner; no agent from this machine changes anything there.
- 2026-12-17 user: 2026-12-17: work_mac routing: mac/t11 retired; send all docket Mac handoffs to work_mac/t7 only, with request IDs and the existing privacy bounds.
- 2026-12-17 user: 2026-12-17: work_mac routing: t7 retired; send docket Mac checks and relays to work_mac/t28, with request IDs and the existing privacy bounds.
- 2026-12-20 user: 2026-12-20 issue-chat, from the owner on work_mac (step docket-s-54c70f994dfd6916): bootstrap --check printed "Automatic updates not enabled", so the Mac had never been enrolled. The owner enrolled it (--enroll --desktop desktop) at 84f97df, then moved the checkout to c865008 (pull request 462). After a full interval, desktop `docket updater check-ins --json` still lists no machines (generation 58, 671c40a) and the Mac schedule-status.json reads {"state":"Scheduled","status":"rejected"}; schedule.err.log is empty. Likely cause, read from code and not confirmed on the Mac: the scheduled run verifies the desktop revision against refs/heads/main and refs/heads/integration only (scripts/updater_schedule.py:692, plist passes no --ref), and 671c40a is on feat/docket-dnc.37.3-split-desk but not on origin/main, and origin has no integration branch, so verify_integration_history raises "revision not in published integration history". A rejected receipt returns before any check-in is sent. Other raise sites for the same status (desktop identity mismatch, receipt state) are not ruled out.
- 2026-12-20 user: 2026-12-20 coordinator: owner marked step docket-s-54c70f994dfd6916 (Mac check-in after #462) done at 19:41Z with no result text. At that time the desktop's 'docket updater check-ins --json' listed no machines, so no check-in from the Mac had landed. Possible causes to check: the Mac's updater still running pre-#462 code until it updates its own source, or its next timer run not yet due. The desktop install receipt still reads generation 58 at 671c40a0 because publishing it is blocked by docket-39o.
- 2026-12-20 user: 2026-12-20 coordinator: work_mac's updater (LaunchAgent loaded at c865008e) polls every 300 s and rejects every receipt, so it never checks in. Likely cause, from the code: the desktop receipt names 671c40a0, which is on the work branch feat/docket-dnc.37.3-split-desk but not on main, and verify_integration_history only accepts commits in the Mac checkout's refs/heads/main or refs/heads/integration, so it raises 'revision not in published integration history'. The poller doesn't record which check failed (schedule-status says only 'rejected'). It should clear once #416 brings the work branch into main and the receipt is republished (docket-39o).
- 2026-12-20 user: 2026-12-20 correction (work_mac read-only check): the rejection isn't the work-branch history check. Every poll fails earlier with 'invalid pinned desktop': work_mac's enrollment.json has only cli, source, token and version, with no desktop {name, id} and no alias, so registration() returns desktop=None, and check-ins would also skip without an alias. Second gap behind it: the LaunchAgent runs with launchd's default PATH (/usr/bin:/bin:/usr/sbin:/sbin) and no --hc, while hc 0.1.23 is at ~/.local/bin/hc, so once the desktop is pinned every poll would be 'offline'. Filed as docket-e7x.2. The history check may still bite after that, until #416.
- 2026-12-21 docket: Backlog: No Go mark or approved epic after editing docket-e7x
- 2026-12-23 user: [instruction ed448cb54c01] From owner chat, 2026-12-23 15:05 EST: diagnosis of the work_mac schedule.err.log the owner pasted for step docket-s-cd3679f526ae5384. The log holds no build error: 41 old "no pinned desktop" lines, then one BlockingIOError on the install lock. The traceback line numbers match the scripts at bf174c23 (2026-12-21) and not later versions, so that run predates docket-e7x.4 (PR 537, finds cargo under launchd and logs build errors) and docket-e7x.8 (PR 569, install lock). Likely cause of the build failures, not confirmed: the Mac still runs that older code, where launchd cannot find cargo and nothing is logged. It also checks in under the alias "desktop", the wrong name docket-e7x.4 describes. Filed owner step docket-s-2a6a7e6ff7a7e10d (update main, revoke, re-enroll as work_mac), so please do not file another. After it: expect a work_mac entry in docket updater check-ins --json, and explain or clear the stale "desktop" entry. Separate finding to check and ticket if you agree: updater_schedule.py _report_checkin sends candidate.revision as running_sha when no managed build is active, so a Mac that never activated a build reports the desktop revision as its own; "Still on 4e42fd8" in the step is therefore not evidence of what the Mac runs.
- 2026-12-23 user: [instruction ed448cb54c01 acting] reading the diagnosis; checking the running_sha finding in updater_schedule.py
- 2026-12-23 user: [instruction ed448cb54c01 done] confirmed updater_schedule.py:516 falls back to candidate.revision; filed docket-e7x.9; no duplicate step filed; waiting on owner step docket-s-2a6a7e6ff7a7e10d, then expect a work_mac check-in and clear the stale desktop entry
- 2026-12-23 user: [instruction b861709790ff] From owner chat, 2026-12-23 15:08 EST, correcting instruction ed448cb54c01: the old checkout was not the whole cause. The owner updated work_mac to 12579cc5 and re-enrolled; the build still failed, and the log now gives the reason: cargo is recorded as an asdf shim, and the shim cannot find asdf under launchd PATH (exit 127). Filed as docket-e7x.10, a bug under docket-e7x with inherited Go; please do not file another. The Mac is enrolled as "Desktop" for now, so this desktop lists both "desktop" and "Desktop". I withdrew step docket-s-2a6a7e6ff7a7e10d, because docket-e7x.10 needs one more revoke and enroll anyway; please file that step after it merges, with the alias work_mac. docket-e7x.3 should stay open until a work_mac check-in is current. The running_sha finding in ed448cb54c01 still stands. Constraint: change nothing on work_mac from here.
- 2026-12-23 user: Owner chat correction to instruction b861709790ff: step docket-s-2a6a7e6ff7a7e10d was not withdrawn; the owner had already marked it done.
- 2026-12-23 user: [instruction b861709790ff acting] reading the correction; e7x.10 already filed by owner chat
- 2026-12-23 user: [instruction b861709790ff done] e7x.10 held for a build model (no duplicate filed); e7x.3 stays open; e7x.9 (running_sha) filed; re-enroll step with alias work_mac to be filed after e7x.10 merges
- 2026-12-24 user: 2026-12-24 coordinator t5cg: after step docket-s-6849e9da92d11ea9 (re-enroll the Mac as work_mac) was marked done, check-ins at 15:33 UTC show no work_mac row. The old 'Desktop' row last checked in at 15:18 (Update failed: check) and has stopped, so the revoke worked; the stale 'desktop' row is from 2026-12-23 20:00. Neither row can be removed: the updater has no command to forget a machine.

---
id: docket-e7x
title: "Adopt the current docket, skills and dotfiles setup on work_mac"
type: epic
status: open
priority: 2
parent: null
blocked_by: []
related: ["docket-4bo"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: null
close_reason: null
---

## Why
Owner, 2026-12-14: he will install and run docket on work_mac from that end, and wants "an adoption session for the work mac to do the same kinds of things we did to retire foreman and import existing work and update the skills and dotfiles repos ... to adopt the changes we have here and keep all the work-specific stuff I have on those".

## Read on 2026-12-14 (through Herdr, nothing changed there)
- docket: installed (0.1.0), checkout on the integration branch, clean, set up for docket. The Mac docket config lists no repos.
- skills and dotfiles: forks with an `upstream` remote, on their default branches, last commits 2026-12-10 and 2026-11-20, 15 and 3 uncommitted files, old-tracker `tickets/` folders (61 and 7 files), no `docket.toml`.
- The old tracker command is still on PATH. Claude Code is installed; pi is not.

## Rules for this work
- This repo is public. No work repo names, account names, host names, paths or ticket contents from that machine go into any file, commit or pull request here. Records of the adoption itself live in the forks on that machine.
- Work-specific content in the forks is kept. Nothing there is overwritten or force-pushed; changes arrive as pull requests on the forks.
- Other repos on that machine are onboarded one at a time, each with the owner saying so.

## Proposed slices (to confirm with the owner before any ticket is approved)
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

---
id: docket-dpw
title: "Work branch 2: read the setting from GitHub's copy of main"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-9fj"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-15
closed: 2026-12-15
close_reason: "docket branch reads work_branch from docket.toml on the cached origin default branch, the same in every checkout; refusals name origin/<default>:docket.toml. Gate 0. The setting itself reaches main by a separate one-line pull request."
---

## For you
The work-branch setting lives on `main`, and docket reads it from GitHub's copy of `main` wherever the command runs. You change where a project's work goes by approving a one-line pull request into `main`, a few times a year. A build cannot retarget its own pull request by editing the file on its branch.

## Why now
You picked "On main, read from GitHub's copy of main" on 2026-12-15 (docket-q-69a0827548d3c3fe). Pull request 200 (docket-9fj) merged reading the setting from the checkout's own `docket.toml`, so in docket's main checkout the command answers `main` and the skills close-out script (their ticket sk-h7n) still cannot publish docket builds.

## Touches
- `docket branch --json`: `work_branch` comes from `docket.toml` as it stands on the remote's default branch (the locally cached `origin/<default>` ref, no network call), not from the working tree
- A clear refusal when that copy cannot be read; an unset key still falls back to the default branch
- A one-line pull request into `main` adding `work_branch = "feat/docket-dnc.37.3-split-desk"` to `docket.toml`, opened by the coordinator once the reading change is built
- README and spec lines on the setting

## Leaves alone
- Every other setting in `docket.toml`: still read from the checkout
- How pull requests are approved and merged
- Projects without the setting: no change

## How to check
After the one-line pull request merges and the checkout has fetched: `docket branch --json` prints the integration branch as `work_branch` in the main checkout and in any worktree. Editing `docket.toml` in a worktree does not change the answer.

## Risk or cost
The answer is as fresh as the last fetch: after you merge a change to the setting, a checkout that has not fetched keeps the old answer. The pull request into `main` runs the Mac check against `main`'s older code, which may show red on that one-line change. `main`'s current docket must tolerate the new key in `docket.toml`; the build checks this before the pull request is opened.

## Visual change
No

## Notes
- 2026-12-15 docket: Backlog: Deferred by request

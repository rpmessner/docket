---
id: docket-9fj
title: "Projects name their work branch; one JSON read for agents"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-15
closed: 2026-12-15
close_reason: "docket.toml can name a project's work branch; 'docket branch --json' prints work_branch and default_branch and refuses a branch the remote lacks. Docket's is set to the split-desk integration branch. Gate 0."
---

## For you
Each project can name the branch its work lands on, and you approve any change to it like any other pull request. For docket that is the integration branch; other projects keep using their default branch.

## Why now
On 2026-12-15 the skills close-out script could not publish a docket build: it assumes work goes to the default branch, while docket's goes to an integration branch that reaches main in batches. I have been opening every docket pull request by hand for that reason. The skills coordinator needs one place to read the branch from (their ticket sk-h7n) instead of keeping a second copy of the setting.

## Touches
- A tracked setting in the repository naming the work branch, changed only by pull request
- One read for agents: per repository, JSON with `work_branch` and `default_branch`; `work_branch` falls back to the default branch when unset
- A clear refusal when the setting names a branch the remote does not have

## Leaves alone
- `config.toml` on your machine: nothing to type there
- How pull requests are approved and merged
- Projects that land work on their default branch: no change for them

## How to check
In docket the read prints the integration branch; in a project without the setting it prints the default branch twice. Point the setting at a branch that does not exist: the read fails and says why.

## Risk or cost
A stale setting after an epic's integration branch is retired would send new pull requests to a dead branch; the refusal covers a deleted branch but not a merely finished one.

## Visual change
No

## Notes
- 2026-12-15 docket: Backlog: Deferred by request

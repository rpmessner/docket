---
id: docket-dnc.16
title: "Empty lists say so on a terminal"
type: task
status: closed
priority: 2
parent: docket-dnc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "merged in PR #23: empty lists explain themselves on a terminal; piped output unchanged"
---

## What to build
On a terminal, `docket ready`, `ls` and `tree` print nothing when there are no results. Ryan ran `docket ready` in this repo on 2026-12-13, saw a blank line and took it for a fault. Print a one-line empty state that explains why, for example: "Nothing ready: 7 open tickets are blocked, 3 in progress." JSON output stays an empty array.

## Acceptance
- [ ] `docket ready` with no ready tickets prints one line naming the blocked and in-progress counts
- [ ] `docket ls` with no matches prints one line naming the filter
- [ ] Piped or `--json` output is unchanged

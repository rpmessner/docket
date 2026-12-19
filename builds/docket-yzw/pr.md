## Summary

Tickets: docket-yzw
Design: None: nothing a user sees changes.

An approved ticket mentioned only in another open pull request's prose counted as in review, so it stayed out of next and wasn't started until that pull request merged. Now a pull request's own tickets are the ones its branch or its `Tickets:` line names.

```text
forge::pull_tickets(branch, title, body)
  tickets in the branch name  +  tickets on the body's Tickets: line
  neither present (older pull requests)  ->  mentions in title and body, as today
used by: stalled's pull index (ready --go pickup, in-review accounting),
         the window's Go pickup and its board review set
```

## Evidence

- `pull_tickets_follow_branch_and_tickets_line_only`, failing first.
- Scratch repo with a fake `gh`, `docket ready --go --json`:
  - branch `feat/demo-0rm-index`, body `Tickets: demo-0rm` plus "Fixes demo-gmm in prose." -> demo-0rm in review, demo-gmm unclaimed (the bug, fixed);
  - body `Tickets: demo-0rm demo-gmm` -> both in review;
  - branch `feat/misc`, no Tickets line, body "See demo-gmm" -> demo-gmm in review (fallback).
- The `stalled` CLI tests' fake pull body said "Fixes <ticket>."; it now uses a `Tickets:` line, which is what those tests mean to model.
- Full gate recorded with closeout at the head.

## Merge Danger

**Door:** two-way

**Blast Radius:** in-review pickup

A pull request that has a `Tickets:` line but names a ticket only in prose no longer holds that ticket in review; every pull request docket publishes has that line.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

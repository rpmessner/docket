---
id: docket-6fl
title: "An idle window burns about half a core: back-to-back polling and re-reads"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-20
close_reason: "Merged as pull request 485."
stage: "end"
---

## For you
An idle docket window uses little CPU, instead of about half a core while nothing changes on screen.

## How to check
With the window open and idle for a minute, `top -p <pid>` stays in low single digits (baseline 2026-12-20: steady 45-70%), file reads (/proc/<pid>/io rchar) drop from about 25 MB/s, and `gh pr list` and `hc exec ... remote snapshot` run at the poll interval, not back to back.

Measured 2026-12-20 on the desktop (installed `docket ui`, a few minutes after launch):
- The main thread was about 4%. The background workers were 45-70% combined, so the cost is reading and polling, not drawing.
- File reads were about 25 MB/s (about 29k read syscalls a second) and writes about 1.3 MB/s. The wait-history lock was open in almost every sample.
- Sampling child processes every 0.25 s for 10 s showed `hc exec --on <mac> -i -- docket remote snapshot --json` running back to back for both enrolled Macs, and `gh pr list` for every configured repo two or three times (docket three times).
- Builds were active at the time (tickets, loop records and worktrees changing), which may set off re-reads on every file event.

Diagnose before fixing: find which refresh triggers fire, how often, and why each re-read is full rather than incremental.

## Visual change
No

## Notes
- 2026-12-20 docket: Backlog: Created without an approved epic
- 2026-12-20 user: 2026-12-20 owner: interactions on the page he had open felt sluggish while this load was running. A sample at the same time showed the main thread under 3% and the background workers at about 60-70% combined. The lag is probably clicks waiting on background refreshes that run back to back, not drawing; confirm that when diagnosing.

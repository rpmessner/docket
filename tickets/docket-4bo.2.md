---
id: docket-4bo.2
title: "Which parts of the docket window assume the repo is on this machine?"
type: task
status: closed
priority: 2
parent: docket-4bo
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:research"]
created: 2026-12-14
closed: 2026-12-14
close_reason: "Research done: no existing seam is serializable; a remote window needs a headless far docket (snapshot and action commands); view code that touches files and tools must move behind it"
---

## Question

Inventory, from the code on the integration branch: every place the window or the commands it calls touch the local filesystem, watch files, call gh, call hc, start the launcher or read config and the clone store. For each: what it needs (read, write, watch, run), how often, and whether the docket command line already offers the same thing as a command with JSON output. The result is the list of seams a remote window must cross.

## Notes
- 2026-12-14 user: 2026-12-14 research: builds/docket-4bo.2/report.md. Gist: the window reads and writes far more than a ticket snapshot (history-derived ages, pull request detail and images, receipts, Undo, readiness settlement, notices, coordinator launch). Model::read and QuestionFeed::read are natural snapshot producers but are not serializable (paths, stores, watches). Graph building, drawers, evidence navigation, pull request parsing and refresh, readiness and retries live in window code and call core directly. ui state and ui events carry navigation and counts, not ticket bodies, histories or pull request detail, and are not a mutation interface. A remote window needs a headless far docket that returns a machine-scoped snapshot plus separate question, session and pull request refreshes, and takes owner actions carrying the version reviewed.

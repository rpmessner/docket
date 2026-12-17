---
id: docket-2ht.1
title: "Desktop publishes a verified last-good install receipt"
type: feature
status: closed
priority: 2
parent: docket-2ht
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 323; desktop receipt published for f2e3332b."
---

## For you
After the desktop installs a merged revision and its relaunched window reports that revision (docket ui state), docket atomically records a last-good receipt: monotonically increasing generation and full source SHA. A merge alone, a failed install or a failed relaunch leaves the previous receipt in force. The receipt stays readable through the desktop CLI with the window closed.

## Why now
Part of docket-2ht (owner Go 2026-12-17 via docket-q-6ac977c77ae0d7dc). Spec: docs/specs/bootstrap.md, decisions 5-7, merged in pull requests 303 and 317.

## Touches
Desktop install path and a new receipt record readable by `docket` on the desktop.

## Leaves alone
The update indicator's look (docket-iim, Pill picked); other parts of the epic.

## How to check
Install a revision with the window open and closed; fail the install, then the relaunch: the receipt only advances after verified success; generation only increases; JSON output is versioned.

## Risk or cost
Runs new code automatically on other machines; keep every step reversible and verified.

## Visual change
No

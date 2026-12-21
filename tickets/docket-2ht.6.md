---
id: docket-2ht.6
title: "Desktop lists each enrolled machine's last update check-in"
type: feature
status: closed
priority: 2
parent: docket-2ht
blocked_by: ["docket-2ht.3"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-17
closed: 2026-12-18
close_reason: "Merged as pull request 353."
---

## For you
Enrolled machines send minimal status (alias, generation, target and running revisions, time, running or closed, a bounded stage or error code) over the same outbound route to a private registry on the desktop, separate from tickets. Unsent failures persist and retry; a delayed failure never replaces a newer success. The desktop shows each machine's last check-in, e.g. "Update failed: build. Still on OLD. Retrying.", and marks missed check-ins stale.

## Why now
Part of docket-2ht (owner Go 2026-12-17 via docket-q-6ac977c77ae0d7dc). Spec: docs/specs/bootstrap.md, decisions 5-7, merged in pull requests 303 and 317.

## Touches
Status messages, the desktop registry and a window view of it. Mockups first.

## Leaves alone
The update indicator's look (docket-iim, Pill picked); other parts of the epic.

## How to check
Fixtures for success, failure, delayed failure after success and a missed check-in; captures of each state for the owner.

## Risk or cost
Runs new code automatically on other machines; keep every step reversible and verified.

## Visual change
Yes

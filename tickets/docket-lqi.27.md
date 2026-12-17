---
id: docket-lqi.27
title: "Stop running the hosted macOS workflow on pull requests"
type: task
status: closed
priority: 2
parent: docket-lqi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 313 (owner merged); installed and relaunched on the desktop at 22dd73b3."
---

## For you
GitHub no longer runs its hosted macOS build for docket pull requests. Mac checks happen on work_mac, where you already have a Mac, through its docket session.

## Why now
The owner on 2026-12-17: "we shouldn't be using that, we have a mac right here". The Mac routine now says coordinators don't dispatch the hosted workflow (pull request 311); the workflow file still runs automatically on pull requests into main.

## Touches
`.github/workflows/macos.yml`: remove its automatic triggers (or the file), keeping the step list available for work_mac's session to run locally (for example as a script it calls). Docs that point at the hosted run.

## Leaves alone
Linux CI, and the steps themselves (work_mac runs the same ones).

## How to check
- A pull request into main starts no hosted macOS job.
- work_mac's session can still run the same steps from the checkout and report per step.

## Risk or cost
Without the hosted job, a Mac regression is caught only if the work_mac check runs; the routine requires it for Mac-specific changes. Small.

## Visual change
No

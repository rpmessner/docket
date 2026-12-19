---
id: docket-2ht
title: "Local updater: follow desktop installs on enrolled machines"
type: epic
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-18
close_reason: "All tickets closed"
---

## For you
my_mac and work_mac follow the desktop automatically: after a merge installs on the desktop, each enrolled machine builds that exact revision (with its paired skills and dotfiles components) in the background, and a running window shows the update indicator and relaunches when you click it.

## Why now
docs/specs/bootstrap.md decisions 5–7 are approved and merged (pull requests 303 and 317). docket-iim (the update indicator, Pill picked) has nothing to report on until this exists. Today Mac installs only change when someone reruns the installer by hand.

## Touches
Per the spec: the desktop's last-good install receipt, the local updater on each enrolled machine (checking, building, staging, Ready, activating, retry), enrollment and revocation, the private status registry on the desktop, the far tab's version line. This is an epic; break it into tickets with `to-tickets` before building.

## Leaves alone
work_mac enrollment (the owner enables it himself); fork rules for work_mac's skills and dotfiles; the indicator's look (docket-iim).

## How to check
The spec's acceptance checks 6 and 7.

## Risk or cost
Large: runs new code automatically on other machines; needs the owner's enrollment on each.

## Visual change
No

## Notes
- 2026-12-17 docket: Backlog: Created without an approved epic

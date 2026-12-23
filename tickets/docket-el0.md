---
id: docket-el0
title: "macOS: badge the app icon with the needs-you count in the Dock and Command-Tab"
type: task
status: closed
priority: 2
parent: docket-1ph
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-21
close_reason: "PR #493 merged at 42df932c and installed; owner marked the work_mac check done (docket-s-e0637aaff6630f16): Dock icon and Command-Tab show the count. Not checked independently: no agent runs on work_mac."
stage: "end"
---

## For you
On macOS, docket's app icon shows a red badge with the number of things waiting on you, both in the Dock and in the Command-Tab app switcher. The count matches the window's own "needs you" total across all projects: open questions, Your steps and pull requests waiting for Approve. The badge disappears at zero and updates as items arrive or are answered, including while the window is in the background.

## Why now
Owner request, 2026-12-18: "it'd be nice to have the number of notifications appear over the icon in osx, in both the command tab & dock".

## Touches
The macOS side of docket-platform (the app's Dock tile badge) and the place the window already computes its needs-you total.

## Leaves alone
Linux, which has no Dock; the in-window counts and their styling; system notifications.

## How to check
On work_mac, with docket in the background: file a question, and the Dock icon and the Command-Tab switcher both show 1. Answer it, and the badge clears. Leave three items waiting, and both show 3, matching the window's total. A unit test covers the count-to-label mapping (0 means no badge, and large counts get a cap such as 99+).

## Risk or cost
Small. Check on work_mac whether the Command-Tab switcher shows the Dock tile badge; if it doesn't, report that before building another mechanism.

## Visual change
Specified
> it'd be nice to have the number of notifications appear over the icon in osx
> in both the command tab & dock

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic
- 2026-12-21 user: Merged in #493 and installed here; the Command-Tab badge was never checked on a Mac

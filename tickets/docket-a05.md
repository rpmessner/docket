---
id: docket-a05
title: "Warn when the CLI and the window run different revisions"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-18
closed: 2026-12-19
close_reason: "Merged as pull request 406."
stage: "end"
---

## For you
When the installed CLI and the running window come from different revisions, the window says so (for example 'The CLI is newer than this window: relaunch'), and docket commands warn when the running window is older than the CLI. On another machine a newer CLI wrote records the older window couldn't read, with no warning.
## Why now
Same incident as the unreadable-hold bug; a version warning would have pointed straight at the cause.
## Touches
The window's source revision (docket ui state) and the CLI's own; the existing update pill (docket-iim) may be the place to show it.
## Leaves alone
The updater itself.
## How to check
With the CLI built at a later revision than the running window, the window shows the mismatch and relaunching clears it; docket commands print one warning line.
## Risk or cost
Small.
## Visual change
Yes

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic

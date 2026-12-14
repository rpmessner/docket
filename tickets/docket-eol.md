---
id: docket-eol
title: "Guided Mac-side setup for the remote window (docket config, repos, checks)"
type: task
status: open
priority: 2
parent: null
blocked_by: []
related: ["docket-4bo"]
supersedes: []
discovered_from: docket-4bo.5
labels: []
created: 2026-12-14
closed: null
close_reason: null
---

## Why
The owner said he will need walkthroughs on the work Mac (his message was cut off, so the exact scope is unconfirmed). The Mac has hc, herdr-app and the docket command line but no docket config.

## What
A guided script (wizard skill) for the steps only the owner can do on the Mac: create the docket config with its repos, any logins, and checks that the far docket answers. No private machine details in the repo.

## Ask first
Which Mac-side steps he meant.

## Acceptance
- [ ] The owner ran the script on the Mac and the far docket answers ready and question listings through Herdr
- [ ] Nothing private about the Mac is in a tracked file

## Notes
- 2026-12-14 user: 2026-12-14: script built and in a pull request; status reset to open by the coordinator (build ended). Stays open until the owner has run setup/work-mac.sh against work_mac and the far checks pass.

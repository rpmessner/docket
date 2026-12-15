---
id: docket-eol
title: "Guided Mac-side setup for the remote window (docket config, repos, checks)"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-4bo"]
supersedes: []
discovered_from: docket-4bo.5
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Script merged in pull request 116. The owner created the docket config on work_mac by hand on 2026-12-14; read back through Herdr: it lists the docket checkout, and ready, questions and coordinator all answer there. docket check there has one expected error (blocker sk-s2q, skills fork not yet on docket; docket-e7x). Onboarding from a remote machine was the wrong design: docket-ftn."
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
- 2026-12-14 user: 2026-12-14 owner, in chat: "I can install on the mac and run a session from that end ... i can handle the docket end from the mac itself until we are ready". The coordinator does not run the setup; the ticket waits on him. Wider adoption of skills and dotfiles on that machine is docket-e7x.

---
id: docket-ftn
title: "Setting up docket on a machine is done on that machine: one local command creates the config and adds the checkout"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-e7x"]
supersedes: []
discovered_from: docket-eol
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "docket repo add --owner, run in a checkout, creates the config if missing and lists the checkout, idempotently, then checks; commands that need a config say so and name it; the remote setup script is removed and the README rewritten; tried by the coordinator in a throwaway home; gate exits 0. Open: not run on macOS."
---

## What happens
Owner, 2026-12-14, trying to set up docket on work_mac: the config file and its folder do not exist there, and the only guided route is setup/work-mac.sh, which runs on the other machine and writes to the Mac through Herdr. "why would you write an onboarding script that runs from a remote machine?"

The script was written from the point of view of the remote window (it proves the far side through the channel the window reads). As onboarding it is backwards: it needs a second machine, a working Herdr link, and it is hard-wired to one machine name. On the machine itself there is no command to do it: `docket repo request` only asks an owner window that the new machine does not have yet, so the owner is left creating a config file by hand.

## What to build
- A local owner command, run in a checkout on the machine being set up, that creates the docket config if missing and adds this checkout to its repo list (idempotent; says what it wrote and where; runs `docket check` and reports). Works with no window, no Herdr and no other machine.
- `docket` run with no config says so and names that command instead of failing quietly or showing nothing.
- The remote script keeps only its real job, checking from the window machine that the far side answers, or is removed; README setup section rewritten around the local command.

## Acceptance
- [ ] On a machine with no docket config, one command in a checkout leaves a valid config listing it; tested in a temporary home
- [ ] Running it twice changes nothing; an existing config keeps its other settings
- [ ] No machine name is hard-wired in the setup path
- [ ] README updated

## Notes
- 2026-12-14 docket: Backlog: Deferred by request

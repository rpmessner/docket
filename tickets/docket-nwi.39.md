---
id: docket-nwi.39
title: "A hold can wait on a parked project, without hourly stall flags, and signals when the project returns"
type: feature
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-21
closed: 2026-12-21
close_reason: "Merged as pull request 503: a hold can wait on a parked project and signals when it returns; gate exit 0 at ab960327."
stage: "end"
---

## For you
A ticket that waits on a project you parked stops showing as stalled every hour. It reads as held on that project, and when you bring the project back, docket tells its coordinator the ticket can resume.

## Why now
Asked by the skills coordinator on 2026-12-21: one of its tickets waits for a parked project, its hold is flagged stale every hour, and coordinators may not ask for a parked project's return. The source and reasoning are in the skills repo, `builds/sk-xr6.58/report.md`, under "Docket change needed".

## Touches
`docket hold ID --reason TEXT --waits-on 'parked-repo:/absolute/main/checkout'`: accepted only when the path is one of the checkout keys `docket coordinator --json` reports and that project is parked at write time. The typed `waits_on` is saved and shown in JSON; `reason` stays display text. The hold kinds' state machine gains this as a coordinator wait: no owner step, no one-hour expiry. While the project is parked the ticket counts as held. When a successful coordinator read shows the park is gone, held and board output carry the project path and a resume signal. The hold stays until released.

## Leaves alone
Parking itself, and who may park or bring back a project. The skills side (go-state.py reading the new signal, its documentation) is the skills repo's work once this ships.

## How to check
CLI tests: the hold is refused for a path that is not a registered checkout and for a project that is not parked; accepted for a parked one, with `waits_on` in `docket hold --list --json`. The ticket is not reported as a stale hold after an hour. After the park is removed, the output shows the resume signal and the hold is still there. A failed coordinator read or a missing checkout is not treated as a return. An existing second ask on the ticket is still diagnosed as a duplicate.

## Risk or cost
Small to medium: a new hold kind in the hold state machine and in the stale-hold accounting.

## Visual change
No

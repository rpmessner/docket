---
id: docket-mko
title: "Park a whole project: the owner sets it aside, it leaves the top bar and gets no notices until he brings it back"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-v4f"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "The owner can park and bring back a project from the picker or with park/unpark --owner; while parked it is out of the top bar, badges, All projects and notices, its pull requests still show, a running build is left running, and coordinator, stalled and capacity report it as parked; gate exits 0. Open: the pull request row does not say parked."
---

## Why
Owner, 2026-12-14, relayed by the skills coordinator (his answer to a step about the gw2, we_go_next_dev and form-engine coordinators sitting on a dialog): "i am purposefully waiting on these, i do not want them to move forward, maybe we can put a parked state on an entire project until i am ready to work on it again and it will not show up in the top bar". Today those three repos report `unreachable` in `docket coordinator --json`, which reads as a fault, and their badges and warnings keep asking for attention.

## What to build
A per-project parked state that only the owner sets and clears (window action on the project in the picker; an owner command). It is owner state, kept with the pins and limits in user config or window state, not in the repo.

While a project is parked:
- It is not in the top bar: no shortcut, no badge, not counted in "+N more need you" or the All projects badge. It stays in the picker under its own Parked group, where it can be opened and brought back.
- All projects leaves it out of both panes.
- `docket coordinator --json` reports it with its own source (`parked`), not `unreachable`, and gives no address.
- No ready or question notices are sent for it; `docket stalled` and capacity do not count it; the window shows no "no coordinator" or stalled message for it.
- Its tickets, Go marks and questions are untouched. Bringing it back restores everything as it was.

## To decide with the owner
- Whether pull requests of a parked project still appear on the Pull requests tab (recommendation: no, with a count on the Parked group).
- Whether a build already running in a parked project is left alone (recommendation: yes; parking stops new work, it does not kill).

## Acceptance
- [ ] Owner can park and bring back a project from the window and by command; agents cannot
- [ ] Rendered tests at 658 and 1198: a parked project with waiting items shows nothing in the top bar and sits in the Parked group
- [ ] `coordinator --json`, `stalled --json`, `capacity --json` and notices tested for a parked project; the JSON shape is documented in the README for the skills repo
- [ ] Spec decision added

## Notes
- 2026-12-14 docket: Backlog: Created without an approved epic

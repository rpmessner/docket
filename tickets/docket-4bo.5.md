---
id: docket-4bo.5
title: "Add the work Mac as a Herdr machine and put the docket command line on it"
type: task
status: closed
priority: 2
parent: docket-4bo
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:task"]
created: 2026-12-14
closed: 2026-12-14
close_reason: "work_mac added by the owner; docket command line built without the window and installed through Herdr; far docket ready answers in about 105 ms"
---

## Question

Owner task with the coordinator's checklist: the Mac reachable over SSH from this machine, added with hc machine add, Rust and the docket command line installed there, one repo with tickets present. Record the machine name and what was installed. Nothing here needs the macOS window.

## Notes
- 2026-12-14 user: 2026-12-14: the Mac answers over SSH by its alias (owner step done). Owner chose (docket-q-1e9f705071c7ce2e): the coordinator installs docket there through Herdr after he adds the machine (owner step docket-s-36dea9c94d5486cc). Owner also said he will need walkthroughs on the Mac (message cut off): write the Mac-side steps as a guided script, see the wizard skill.
- 2026-12-14 user: 2026-12-14 done by the coordinator through Herdr: machine name work_mac (connected, hc 0.1.23, macOS 26 arm64). Cloned the public docket repo to dev/utils/docket under the home folder at 9cd0393 (integration branch), Rust stable via the repo's mise.toml, and installed the command line with cargo install --path crates/docket-cli --locked --no-default-features (no window): it built with no changes and docket is on the non-interactive PATH. The clone itself is the repo with tickets (docket ready returns 5.7 KB). docket check there reports one missing foreign blocker because no docket config exists on the Mac yet. Measured from this machine, 8 calls each: hc exec true median 76 ms; hc exec docket ready --json median 105 ms; hc file read one line median 7 ms. Not yet done: a docket config on the Mac, the Mac-side walkthrough the owner asked for, behaviour when the link drops.

---
id: docket-4bo.1
title: "What do Herdr's machine connections give docket to build on?"
type: task
status: closed
priority: 2
parent: docket-4bo
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:research"]
created: 2026-12-14
closed: 2026-12-14
close_reason: "Research done: bounded far commands via hc exec --json; no file watch, no live byte stream; outcome unknown on a lost reply; latency unmeasured until the Mac is added"
---

## Question

From Herdr's own manuals and a probe on this machine: how a command, a file read and a long-lived stream run on another machine (hc run, exec, file with --on; anything streaming); the time each costs per call; whether one connection is reused; what a caller sees when the link drops and when it returns; how a machine is named and listed. Facts only, with the command that showed each.

## Notes
- 2026-12-14 user: 2026-12-14 research: builds/docket-4bo.1/report.md. Gist: hc exec --json --on MACHINE runs a bounded far command with no terminal (60 s default, 600 max; with --json the transport exits 0 and the child's code, timeout and truncation are fields to check); hc file read/write/edit work on the far side; Herdr keeps a far core and appears to reuse the connection (inferred); machine state is connecting, connected, unreachable or needs_login in hc machine ls --json; terminals on the far machine list and message with machine/tN addresses; there is no file watch and piped run output is not a live stream; a lost reply means the outcome is unknown. Unmeasured until a machine exists: real latency, failure codes mid-call. Commands to run then are in the report.

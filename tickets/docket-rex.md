---
id: docket-rex
title: "Command line help is a parts bin: 58 lines, three ways to park, migration plumbing in go --help"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-akf"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Default help is 24 lines in six groups (was 77); migration and repair commands have their own help page; go and triage help say what they do; every command path still routes to the same job and the agent guide is unchanged; gate exits 0. Open: nothing."
---

## Why
Critique point 13. `docket --help` prints 58 lines; parking lives under `triage park`, `park-unmarked` and `go --clear`; `go --help` still carries migration notes.

## What
Hide migration verbs from the default help once every repo has migrated (keep them working), group the rest by what the reader is doing, one verb per intent. Agents read this help too: the skills repo must be checked for every verb that moves.

## Acceptance
- [ ] Default help fits one screen and is grouped by intent
- [ ] Migration verbs still work and are listed under one "migration" help topic
- [ ] No skills command breaks; guard expectations unchanged or owner-approved

Source: the outside design critique of 2026-12-14 (a subagent playing a blunt product designer, read-only, from the spec, README, window code and about 20 captures of made-up data). Each claim below was "seen in a capture" or "read in code" by the reviewer; re-check it against the current window before building, since several pull requests have merged since.

## Notes
- 2026-12-14 docket: Backlog: Deferred by request

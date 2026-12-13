---
id: docket-dnc.22
title: "Help: fixes from the fresh-agent test"
type: task
status: closed
priority: 2
parent: docket-dnc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "merged in PR #34: docket init, check --all, clearer errors, window ownership warning; the eight fresh-agent tasks replayed with no blocking stumble"
---

## What to build
A fresh agent used docket from its help alone (builds/docket-dnc.17/evidence/help-check-report.md). Fix what it stumbled on:

1. Starting from nothing: there is no stated recipe for tickets/ and docket.toml. Add `docket init` (creates tickets/ and docket.toml with a prefix, refuses to overwrite) or, if init is out of scope for the spec, put the exact recipe in `--skill`, top-level help and `new --help`.
2. Errors name the missing prerequisite and show a valid example: missing tickets/, ambiguous or missing prefix, `questions require docket.toml` (show the `prefix = "..."` line).
3. `docket ui`: help and `--skill` say an open window may be the user's; run `ui state` first; the current repo does not select a window; bound the first `events` example with `--since`.
4. `docket check`: say what it validates and show one failing example with its message. The agent renamed a report to wrong.md, moved a build folder to another id and used report-r1.md, and check still said valid in an uncommitted repo: decide whether that is a bug (staged-only scope?) and fix or document it.
5. `doc path --next`: show first and second report paths side by side and say the folder and first file are created by the caller.
6. `ready` after closing a child: the agent could not tell why an epic never became ready; say so in help.

## Acceptance
- [ ] Each stumble in the report is fixed or answered in help, with a test where it is behaviour
- [ ] A second fresh-agent run of the same eight tasks records no stumble rated blocks

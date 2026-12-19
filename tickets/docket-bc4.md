---
id: docket-bc4
title: "Loop records: parse stage-log lines into a stage_log array"
type: feature
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-19
close_reason: "Merged as pull request 385."
stage: "end"
---

## For you
`docket doc show loop --json` returns each `- Stage log: {json}` line from a build's loop record as a typed entry in a `stage_log` array (at, from, to, graph, reason, evidence, foreman, kind), in file order, instead of leaving them under `unknown`. A malformed stage-log line is reported with its line number, not dropped.

## Why now
The skills factory (sk-xr6.4) now writes these lines into every build's loop record. Nothing reads them yet, so it isn't blocking, but tools that want a build's stage history should read it from docket's parse, not re-parse the file.

## Touches
The loop document parser and its JSON output.

## Leaves alone
How the lines are written (the skills side); the window.

## How to check
A loop record with two stage-log lines and one event shows both in `stage_log` with their fields, and `unknown` no longer holds them; a broken JSON line is reported with its line number.

## Risk or cost
Small: one parser and its output schema; consumers of `unknown` (none today) would see fewer entries.

## Visual change
No

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic

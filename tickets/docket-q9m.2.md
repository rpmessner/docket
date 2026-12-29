---
id: docket-q9m.2
title: "Ordinary instructions are docket records, with outcome, stop and resume"
type: task
status: closed
priority: 2
parent: docket-q9m
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-26
closed: 2026-12-27
close_reason: "Ordinary instructions are docket records with outcome, stop and resume; merged in #626"
stage: "end"
---

## For you
An instruction from you to a coordinator, and what the coordinator did about it (seen, acting, paused, done, stopped), is a docket record with its own command, not a note that a script parses.

## Why now
Row 1 of sk-hcd. Today `docket instruction` types only abandon. instruct.py keeps ordinary instructions as `[instruction <id>] …` notes and parses them for outcomes, stops and resume (skills `dispatch/scripts/instruct.py`, lines 77-336). Dotfiles' guards need the verb names (condition 1). Each move runs as one chain: docket ships the command, dotfiles' guards accept both forms, foreman and skills switch their callers and leave a forwarding script with the same output, dotfiles drops the old name, and skills deletes the forwarder.

## Touches
- `docket instruction`: an ordinary kind with `outcome seen|acting|paused|done`, `stop` and `resume`, and the pending list that go-state reads
- Reading the existing instruction notes, so open instructions carry over
- `docket contract --json`: publishes the verbs

## Leaves alone
- Finding the instruction's terminal with Herdr (instruct.py's `terminal()`), which stays in skills
- The abandon kind

## How to check
Tests: an instruction note written today reads back as an ordinary instruction; outcome, stop and resume give the same states instruct.py gives; `docket contract --json` lists the verbs.

## Risk or cost
Medium: existing notes must read back the same, or open instructions get lost.

## Visual change
No

## Notes
- 2026-12-26 docket: Backlog: Created without an approved epic
- 2026-12-26 user: Reviewed; publish waits for docket-cfm, which fixes the gate_locks test (live_orphaned_holder_is_resolved_via_proc_fd) that failed the docket-ivk and docket-n0r.12 publishes. Coordinator stopped the queued publish to save gate time; republish after docket-cfm merges.

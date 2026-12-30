---
id: docket-q9m.6
title: "docket records plan: which files a close-out publishes as records"
type: task
status: closed
priority: 2
parent: docket-q9m
blocked_by: ["docket-ivk","docket-p9m.12","fm-0v5.13"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-26
closed: 2026-12-29
close_reason: "Not needed: it moved logic out of closeout.py, which is deleted; owner accepted closing these leftovers (sk-q-c1de45b49169500b, instruction e68ad1cbaefa on docket-q9m)"
---

## For you
Docket says which build files are change documents and which are records, and what goes in the records commit, so closeout.py stops keeping its own list.

## Why now
Row 4 of sk-hcd. closeout.py builds the documents and records tree itself (`build_records`, `write_documents`, `records_tree`). Docket already owns the change-document filter (`publish_document` in `gate_carry.rs`) and the records merge policy. After the merge-friction live week (docket-p9m.12) and docket-ivk (same filter). Each move runs as one chain: docket ships the command, dotfiles' guards accept both forms, foreman and skills switch their callers and leave a forwarding script with the same output, dotfiles drops the old name, and skills deletes the forwarder.

## Touches
- A new read, `docket records plan --json`: change documents, records, and the records tree for a ticket or a whole checkout

## Leaves alone
- Pushing branches and opening pull requests, which stay in skills
- The records merge policy

## How to check
Tests: the plan matches what closeout.py publishes today for the same build folders, including the ones docket-ivk leaves out.

## Risk or cost
Small; a read only.

## Visual change
No

## Notes
- 2026-12-26 docket: Backlog: Created without an approved epic
- 2026-12-26 user: Dotfiles (dot-uef) takes exact verb names from 'docket contract --json': this ticket also lists its command, flags and new JSON fields there. Done when includes the contract entry.
- 2026-12-26 docket: Backlog: Deferred by request
- 2026-12-26 user: Paused by the owner (docket-q-17473c1bcaec1cde, instruction 9a42ce367b83): back to its current approval when fm-0v5.13 closes; the foreman coordinator will say so.

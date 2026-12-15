---
id: docket-4bo.14
title: "Remote slice 2: answer a far question, with drafts and never-twice sending"
type: task
status: closed
priority: 2
parent: docket-4bo
blocked_by: ["docket-4bo.10"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Far questions can be answered from this window: drafts kept here, one reservation per request, lost replies reconciled by request id before Send again is offered, changed questions sent back for review; gate exits 0 on the integration tip. Open: owner trial against the real work_mac; raw timestamp on the Confirmed line."
---

## What to build
Slice 2 of docs/specs/remote.md (R9, R11, R12): the far act command with action ids and receipts, and in the window answering, setting aside, asking for evidence and reopening a far question. Drafts stay on this machine and survive a dropped link and a restart. Sent, not confirmed; Send again only after a checked absence and an owner click; a question changed underneath is shown again before submit. Action state machine as the spec table.

## Acceptance
- [ ] act command with receipts tested for repeat refusal, crash between write and reply, and a changed version
- [ ] Action state table with a pure step, tested
- [ ] Rendered tests for draft, sent not confirmed, refused and changed underneath
- [ ] Owner trial with disposable questions on work_mac

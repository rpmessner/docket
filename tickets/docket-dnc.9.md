---
id: docket-dnc.9
title: "Window: drawer for tickets and documents"
type: task
status: closed
priority: 2
parent: docket-dnc
blocked_by: ["docket-dnc.7"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "merged in PR #32: drawer with rendered Markdown, documents and Back; coordinator opened a ticket and a brief on the real window"
---

## What to build
The right-hand drawer (decision 25): ticket metadata, what it waits on, what it unblocks, its documents, the full ticket text as Markdown; a document opens in the same drawer with a way back; a ticket with an open question links to it.

## Acceptance
- [ ] States and copy: nothing selected, document missing, ticket has no text
- [ ] Opening a ticket from the Dashboard and from the Graph shows the same drawer
- [ ] Ryan checks it against the prototype

Spec: docs/specs/docket.md (approved 2026-12-12). Design pack: docs/specs/docket.design.md.

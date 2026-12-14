---
id: docket-lpu
title: "A hold disappears when a sync rewrites its ticket file"
type: bug
status: closed
priority: 1
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "A transient blocker no longer reads as a revoked approval; holds end only by release, owner step outcome, or a closure seen on two full reads; main checkout only; tests and gate pass."
---

From the skills coordinator 2026-12-13: 'docket hold sk-t9u.2 --waits-on sk-t9u.3' vanished without a release while its target was still in progress, right after the main checkout fast-forwarded. Both ticket files were rewritten in place by the merge and sk-t9u.2's merged copy briefly said in_progress. The window then announced the ticket as ready. If a hold is dropped whenever its ticket is seen in_progress (or not ready), a sync can erase it.

Related: docket-pbu (ready notices wait for the tree to settle) removes the false notice; this is the lost record.

## Acceptance
- [ ] Reproduce: hold a ready approved ticket on another ticket, rewrite its file through in_progress and back as a fast-forward does; the hold is gone today.
- [ ] A hold is removed only by release, by its target closing (or the owner resolving), by the held ticket closing, or by the documented expiry; never by a transient status seen during a read. State the rule as a table.
- [ ] Cleanup runs only from the main checkout after a settled read (same rule as ready notices).
- [ ] Tests for a sync that passes through in_progress and through a missing file.

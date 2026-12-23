---
id: docket-yvy
title: "Work approval 2: refuse incomplete filings and Go on an incomplete ticket"
type: feature
status: closed
priority: 2
parent: null
blocked_by: ["docket-ckt"]
related: ["docket-wzf"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Incomplete filings, edits and reopens are refused at the command with the spec diagnostics; no route grants Go to an incomplete ticket; batches are all-or-nothing; existing and inherited marks unchanged. Gate 0 on 8dc1f5a."
---

## For you
An agent must correct an incomplete filing before you see it. The command names every gap and shows how to retry.
## Why now
A card alone cannot stop another command from granting Go on a title.
## Touches
Core writes under lock, every direct grant, new, update, reopen, check warnings, CLI help and agent examples.
## Leaves alone
Existing marks, inherited Go, parking, ticket format, the window and pull approval.
## How to check
In a scratch repo, omit both scope lines. Compare stderr with the Work approval spec and retry from that alone.
Verify no partial writes on refusal, even for bulk grants and racing edits. Check an approved epic's new child,
reopen, a hand-written ticket, a check warning and a repair that preserves Notes.
## Risk or cost
Old scripts that file only a title will fail. Update callers and fixtures before enabling the rule.
## Visual change
No

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
- 2026-12-21 user: 2026-12-21 coordinator t5cg: moved from the Visual change line so docket reads it as No: command line and check text only; the card is slice 3. The spec says Yes here: slice 1 should correct that line or explain it.
- 2026-12-21 user: 2026-12-21 coordinator t5cg: moved from the Visual change section: Spec: docs/specs/work-approval.md (pull request https://github.com/rpmessner/docket/pull/173).

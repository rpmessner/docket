---
id: docket-6ij
title: "Commit check: let a project exempt fixture paths from the document-path rule"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merged as pull request 393."
stage: "end"
---

## For you
Docket's commit check rejects files named like documents (SPEC.md, REQUEST.md) outside the document paths, even when they are test fixture data. In skills build sk-i4k.3, fixtures under evals/code-review/fixtures/ had to be renamed to .txt to get past it. Let a project list paths the rule ignores.
## Why now
Reported by the skills coordinator from sk-i4k.3. Nothing is blocked today: the build renamed its files.
## Touches
The document-path rule in docket's commit check and a per-project setting in docket.toml.
## Leaves alone
The rule everywhere outside the listed paths; projects without the setting.
## How to check
With evals/**/fixtures/ listed, a SPEC.md there passes; the same file elsewhere is still rejected; without the setting nothing changes.
## Risk or cost
Low; an overbroad pattern could hide misplaced documents, so patterns must be explicit paths.
## Visual change
No

## Notes
- 2026-12-19 docket: Backlog: Created without an approved epic

---
id: docket-dnc.4
title: "Documents and check: doc path, check, docket.toml"
type: task
status: closed
priority: 2
parent: docket-dnc
blocked_by: ["docket-dnc.2"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "merged in PR #11: doc path, check and docket.toml; check agrees with foreman on four repos; gate passes"
---

## What to build
The document layout docket owns (decisions 14, 15), `docket doc path`, `docket check` (ticket validity plus layout), and per-repo `docket.toml` holding the id prefix and document allowances; for a repo not cut over, foreman's config is read read-only (decision 13). `check` warns when a `stage` key or `questions/` appears in a repo whose hooks still call foreman (decision 9).

## Interfaces
Produces: path resolution to the main checkout from a worktree, consumed by the question commands.

## Acceptance
- [ ] `check` refuses a new Markdown file outside the layout and names the `docket doc path` command for it; accepts one inside; same exemptions as foreman
- [ ] `doc path` output equals foreman's for every kind, including from a worktree
- [ ] `check` over the largest repo finishes in under 100 ms
- [ ] `check` agrees with `foreman check` on the seven existing repos

Spec: docs/specs/docket.md (approved 2026-12-12). Design pack: docs/specs/docket.design.md.

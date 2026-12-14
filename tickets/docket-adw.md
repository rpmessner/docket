---
id: docket-adw
title: "Remove the old in-tree question and step files left after records moved to the clone store"
type: chore
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: docket-dnc.38
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Every in-tree record copied to the clone store and checked by id; the untracked question and step files were deleted from the main checkout with the owner agreeing (docket-q-35cc9bf947bb5c4a). The 11 tracked question files stay: two core tests read them as old-format samples, and they hold nothing private. Legacy go lines in main checkout ticket files remain an owner migration."
---

## Why
Since docket-dnc.38, questions and steps live in the clone store. The main checkout still has untracked files under `questions/` (and possibly `steps/`), and one old step file holds private machine details: it must never be committed or quoted. The main checkout also has modified ticket files with legacy go lines; migrating those is an owner action.

## Acceptance
- [ ] Confirmed every in-tree record exists in the store, then the in-tree files are removed from the working tree with the owner agreeing to the deletion
- [ ] Any tracked legacy question or step file is handled by a reviewed commit; `docket check` passes
- [ ] The legacy go lines in main checkout ticket files are migrated by the owner, or the reason to keep them is written down

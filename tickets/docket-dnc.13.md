---
id: docket-dnc.13
title: "Formal check of the merge approval rule"
type: task
status: closed
priority: 2
parent: docket-dnc
blocked_by: ["docket-dnc.12"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Property stated and checked against the built machine (exhaustive over a finite projection) and across core, hook and pi guard (437 file sets, zero differences). Two command-dispatch counterexamples filed against the hooks in their own repo; a fix build is running there. Re-run with the verify-merge skill."
---

## What to build
The design pack marks the question machine "Formal check: recommended": a merge happens only on an answered confirm question that accepted it. Ryan starts `create-formal-verification-skill` on the built code for that property; it leaves a repo-local verify skill.

## Acceptance
- [ ] The property is stated and checked against the built question machine and hook rule
- [ ] Any counterexample is filed as a ticket

Spec: docs/specs/docket.md (approved 2026-12-12). Design pack: docs/specs/docket.design.md.

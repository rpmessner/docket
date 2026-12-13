---
id: docket-dnc.1
title: "Workspace and guardrails"
type: task
status: closed
priority: 2
parent: docket-dnc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Workspace, lint table, gate and guards merged as docket PR #5; gate passes; unwrap probe failed the gate. The acceptance line for the global commit hook moved to skills ticket sk-9rl, approved by Ryan 2026-12-12; until it lands the lint configuration is protected by the in-repo gate and review only."
---

## What to build
The Rust workspace in three layers (core library, command line, window crate stub) with one-way dependencies, Rust pinned by mise, and the guardrails from decision 4: the strict lint table in one workspace-level table every crate inherits, clippy.toml, cargo-deny, the lint-floor check, the gate commands, and the global commit-hook rule that refuses an agent commit touching the lint configuration. Research: builds/dot-vi4.11/report.md in dotfiles. Any lint relaxed for pixel arithmetic in the window crate is a named, commented exception in this first commit.

Ask first: Ryan approves the first commit that creates the lint configuration.

## Acceptance
- [ ] `docket --version` runs from a release build
- [ ] The gate commands pass on a clean checkout
- [ ] A deliberate `unwrap()` on a scratch branch fails the gate
- [ ] An agent commit that edits the lint table or lint tool files is refused by the hook; a commit adding a dependency is not
- [ ] Ryan approved the lint configuration commit

Spec: docs/specs/docket.md (approved 2026-12-12). Design pack: docs/specs/docket.design.md.

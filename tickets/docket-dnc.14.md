---
id: docket-dnc.14
title: "The docket repo uses docket for its own tickets"
type: task
status: closed
priority: 2
parent: docket-dnc
blocked_by: ["docket-dnc.3","docket-dnc.4"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "merged in PR #15: hook runs docket check and refused a broken ticket; foreman check still accepts the repo; gate passes"
---

## What to build
An early, docket-only slice of the cutover (spec decision 28), so every later docket build exercises the tool it is building. In this repo only: the commit hook runs `docket check`; AGENTS.md names `docket` for ticket and document commands; a tracked docket.toml holds the prefix and document allowances; an install step puts a release build of `docket` on the path (the dotfiles install task proper stays with docket-dnc.11). Dotfiles and skills are untouched and keep foreman's verbs until docket-dnc.11.

Ask first: anything that changes another repo, or removes foreman from this machine.

## Acceptance
- [ ] A commit in the docket repo runs `docket check`, and a ticket with a broken header is refused by it
- [ ] `docket ready`, `show`, `new`, `update`, `note`, `close` and `doc path` are used for one real ticket's full life in this repo, and `foreman check` still accepts the resulting files (other tools can still read them)
- [ ] No instruction in this repo names a foreman command
- [ ] The installed binary is a release build and reports its version

Spec: docs/specs/docket.md (approved 2026-12-12). Added 2026-12-12 at Ryan's direction, to self-host early.

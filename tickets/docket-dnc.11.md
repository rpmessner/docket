---
id: docket-dnc.11
title: "Cutover: dotfiles, skills and docket"
type: task
status: closed
priority: 2
parent: docket-dnc
blocked_by: ["docket-dnc.10","docket-dnc.14","docket-dnc.17","docket-dnc.4","docket-dnc.6"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "cutover complete: dotfiles, skills and docket run docket check in their hooks, skills name docket, interim Herdr view removed (PR #41), mutation run reported (PR #40)"
---

## What to build
Decisions 28, 29: an install task in dotfiles (`cargo install` from the repo, Rust pinned by mise); the three repos' git hooks call `docket check`; their agent instructions and the `foreman` skill's ticket section name `docket`; each gets a tracked docket.toml; the interim Herdr view and its stand-in scripts (mod/) are deleted and its questions.json entries migrated to question files where still useful. Other repos keep foreman's ticket verbs. Mutation testing on the core is run and reported.

Ask first: cutting over any other repo, or removing foreman's ticket verbs anywhere.

## Acceptance
- [ ] A commit in dotfiles runs `docket check`
- [ ] No skill or agent instruction in the three repos names a foreman command
- [ ] The interim Herdr view is gone and the docket window shows the three repos
- [ ] Skills changes pass that repo's check and go through their own PR

Spec: docs/specs/docket.md (approved 2026-12-12). Design pack: docs/specs/docket.design.md.

## Notes
- 2026-12-13 user: 2026-12-13: Ryan accepted question docket-q-a803719ba89b740d. Interim view removed (mod/ deleted, Herdr link removed); its 15 questions were all settled or moot, none migrated; private copy kept in builds/docket-dnc.11/evidence/.

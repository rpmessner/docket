---
id: docket-dnc.2
title: "Read tickets: show, ls, ready, tree"
type: task
status: closed
priority: 2
parent: docket-dnc
blocked_by: ["docket-dnc.1"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "show, ls, ready and tree merged as docket PR #8; agree with foreman on 973 tickets in 8 repos apart from the approved fixes; about 6 ms per read on the largest repo; gate passes. Local-date fix and status table moved to docket-dnc.3."
---

## What to build
Parse the existing ticket files in the core and the read verbs on the command line (decisions 6, 7, 10, 13 for repo and prefix discovery without docket.toml). JSON when piped, text on a terminal, `--json` forces JSON. Quirk fixes: natural id sort, local dates, `ready` leaves out a ticket whose parent is closed, the hold status dropped. Format contract: builds/dot-vi4.1/report.md in dotfiles.

## Interfaces
Produces: the core ticket model and repo discovery, used by every later ticket.

## Acceptance
- [ ] Differential test: over every ticket in the seven existing repos, `docket show --json` equals foreman's; `ls`, `ready` and `tree` equal foreman's except the listed fixes
- [ ] Each fix has its own test showing old and new behaviour
- [ ] Property test: parse, write, parse is stable
- [ ] Any read command over the largest repo finishes in under 30 ms in a release build (baseline about 276 ms), with the measurement in the report
- [ ] Works with no docket.toml: prefix inferred from existing tickets

Spec: docs/specs/docket.md (approved 2026-12-12). Design pack: docs/specs/docket.design.md.

---
id: docket-4bo.9
title: "Write the remote window spec: one docket window with a Local / machine switch, over Herdr"
type: task
status: closed
priority: 2
parent: docket-4bo
blocked_by: []
related: ["docket-ftn"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Draft spec docs/specs/remote.md written and linked: machine switch, link and action state tables, far command contract, coordinators; owner decisions marked with sources, proposals marked as needing the owner; four owner questions filed on docket-4bo; eight build slices proposed in the report. Draft only: not approved for building."
---

## Why
The epic ends in an approved spec. Every research question is now answered and the owner tried the read-only prototype against the real work_mac checkout on 2026-12-14: "Yes: fast enough, build the real thing this way" (docket-q-efd827b9e63f5fab).

## What to write
A spec section (docs/specs/docket.md, or docs/specs/remote.md linked from it) for the remote side of the window, built only from the decisions recorded on docket-4bo and its closed children (4bo.1 to 4bo.8), plus:
- From the owner trial: he could not tell whether a pull request row came from this machine or the far one, and an empty Go tab looked broken. The spec says how every screen shows which machine it is reading, what is the same from both machines (pull requests come from GitHub) and what is per machine (Go marks, questions, steps, limits), and what each empty state says.
- The headless far side: the snapshot command and the versioned owner-action commands, their JSON, action ids and refusal of repeats.
- Refresh, caching, the dropped-link states and the not-connected state, as a state machine table.
- Far coordinators: start and Focus through Herdr.
- Setting a machine up is local to that machine (docket-ftn); the spec does not depend on the remote setup script.
- Out of scope and deferred items, named.
Then a proposed ticket breakdown in vertical slices, each one something the owner can try, with blockers. The build proposes; the coordinator files.

## Acceptance
- [ ] Spec written with numbered decisions, each traced to an owner decision or marked as a proposal needing one
- [ ] Open decisions listed as questions for the coordinator to file, each with a recommendation
- [ ] State machine tables for link and action states
- [ ] Proposed slices in the report
- [ ] No code changes

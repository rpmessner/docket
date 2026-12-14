---
id: docket-dnc.43
title: "Coordinator roles: one required global coordinator, separate repo coordinators"
type: feature
status: closed
priority: 2
parent: docket-dnc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Explicit global and repo coordinator roles in core, window and coordinator --json; tests locked out of live Herdr and real config; plain gate ok on merge with 3290324"
---

## Why
Owner, 2026-12-14: 'I shouldn't launch a coordinator from the docket window and surprise it's the global one not the docket-specific one; maybe we should require a global one and then we can launch individual project coordinators; it feels a bit confused.' Today the global coordinator is an address in config, it also works as docket's own coordinator, it has no label and runs outside any checkout, and a repo's status line can show it where a repo coordinator is expected.

## Proposed model (needs the owner's answer before a spec)
- Two roles, two labels, never the same session: global coordinator (exactly one, required, covers repos that have none) and repo coordinator (none or one per repo, started from that repo's checkout).
- The global one is found by its label, not by an address in config. It owns no repo.
- A repo's status line has four states: its own coordinator; none, covered by the global one; none and no global one; ended. Start in a repo always starts that repo's coordinator.
- The window says when there is no global coordinator and offers to start it, in one place that is not a repo's status line.
- Docket gets its own repo coordinator; the session that is global today stops coordinating docket.

## Acceptance
- [ ] Spec decision with the role table and the status line states; the link table in docket-core follows it
- [ ] No path where Start in a repo returns the global coordinator
- [ ] Missing global coordinator is visible and startable
- [ ] Launcher and skill changes named for the skills repo (filed there by its coordinator)
- [ ] Owner config migration written as an owner step; agents do not edit his config

## Notes
Touches decisions 35 and 37. Related: sk-nda.18 (accept the global fallback on focus) may become unnecessary.

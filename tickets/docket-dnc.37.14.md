---
id: docket-dnc.37.14
title: "Backlog: one place to park tickets, with its own tab"
type: feature
status: closed
priority: 1
parent: docket-dnc.37
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Backlog tab with Bring back, Mark go and Close as stale; Go rows park with an optional reason; Not now removed; gate passes."
---

Owner request 2026-12-13, design chosen in question docket-q-b56ad8ff2b918ec6 (option A).

Backlog is the existing deferred status, shown under the name Backlog everywhere. A ticket in the Backlog is not Ready, not in Go and not in the Board columns.

## Acceptance
- [ ] A fifth ticket tab, Backlog, lists the selected repo's parked tickets oldest-parked first, with when and why each was parked. Its count shows on that tab only, never on the repo button.
- [ ] Each row: Bring back (returns to open, so it appears in Go), Mark go (bring back and approve), Close as stale, and the title opens the ticket in the reading pane; Close returns to the Backlog.
- [ ] Go rows offer Backlog in place of Not now. Not now and its store are removed; existing not-now entries are migrated to nothing (rows simply reappear) and check no longer expects the folder.
- [ ] Timeline's Defer is renamed Backlog and does the same thing.
- [ ] Parking asks for an optional one-line reason, kept on the ticket with the date.
- [ ] Command line: a verb to park and to bring back with --owner, and a list with --json.
- [ ] Parking edits the ticket file (record, decision 34); spec and README updated.
- [ ] Captures at 658, 1198 and wide; empty Backlog state has copy.

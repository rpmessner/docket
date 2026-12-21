## Summary

Ticket records that existed only in the main checkout, published per decision 47.

```diff
 tickets/
+├── docket-4bo.10 … docket-4bo.16   # the seven remote window slices, chained by blockers (slice 1 is building)
 ├── docket-4bo.md                   # the owner's four decisions on the draft spec
 ├── docket-eol.md                   # closed: the owner set docket up on work_mac
 ├── docket-r1l.md                   # closed: the owner confirmed the app menu entry
+├── docket-e7x.md                   # Backlog: adopt the current setup on work_mac (brief in builds/)
+├── docket-ftn.md                   # Backlog: set docket up with one local command
+├── docket-fow.md                   # Backlog: built work awaiting an owner trial looks idle
+├── docket-mko.md                   # Backlog: park a whole project
+└── docket-vpx.md                   # Backlog: a leftover route to no Go from a build worktree
```

## Evidence

- `scripts/gate.sh` exits 0 on this branch, including `repository_tickets_round_trip`, which reads every ticket file. (The previous records pull request skipped the gate and broke that test.)
- `docket check` on this branch: valid, no warnings.
- Nothing to try: ticket files and one brief, no code.

## Merge Danger

**Door:** two-way

**Blast Radius:** none

Ticket files only.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

## Summary

Tickets: docket-nwi.29
Design: None: nothing a user sees changes.

Approved work under a ticket that closes keeps its place in line. When docket-xg4.37 merged and closed, its two approved children silently dropped out of the Go queue; they had to be moved by hand.

```diff
 eligibility for a child with inherited Go (go_from unchanged: the marked epic)
-  immediate parent closed -> not eligible
+  closed task parent no longer blocks; it never grants Go it didn't have
   explicit Go, Backlog, holds, open deps, closed-epic boundary: as before
 docket ready --go, docket capacity, the window's slot ranker
   all read one rule: Repository::ready_go_with_live
+docket check: warns for each open child of a closed non-epic parent
```

The window may now show these children in its slot counts, grant badges and queue order, because they are approved work; nothing is drawn differently.

## Evidence

- **Before:** both children had `go_from: test-1` and `pickup: unclaimed`, then `[]` after their parent closed; `docket check` gave no warning.
- **After:** 56 CLI tests pass. After the parent closes, both children keep their pickup and Go source, capacity grants them both, and `ready --go` reports the grants. A direct Go replaces inherited Go, a hold prevents a grant, and Backlog removes the child. Closing a directly approved task doesn't approve its unapproved child.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 40471667 on base 40833877.

## Merge Danger

**Door:** two-way

**Blast Radius:** go-queue

Approved children of closed tasks start competing for slots again; no approval is created.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

## Summary

Tickets: docket-p9m.19.1
Design: None: nothing a user sees changes.

First step of "Don't run builds that edit the same files side by side" (docket-p9m.19): docket now records, next to each grant, whether the build would collide with work in flight. It only observes; who gets a slot doesn't change.

```text
on grant / start / verdict change (machine-local wait history)
  footprint(ticket) = `Paths:` in ## Touches
                    + worktree commits vs cached target tip
                    + staged / unstaged / untracked paths
                    + pinned open PR changes
  verdict = clear | exact_overlap | unknown_footprint | unavailable_roster
rank passes never read the verdict
```

Snapshots are taken before the slot lock and never fetch; the locked read rejects pins another capacity read superseded. A stopped build keeps its unpublished paths; a merged PR keeps its claim until the launch target contains the merge.

## Evidence

- **Before:** the grant history held `Null` where `exact_overlap` belonged; a renamed file scored `clear`; a newer PR head produced no change; malformed collision metadata erased the review lookup and granted two tickets instead of one.
- **After:** all 43 slot tests pass. With and without an overlapping draft, the same tickets are granted in the same order. Forge-boundary and merge-visibility tests pass, plus 4 verdict, 24 history and 17 rank tests.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at ecd68c8d on base 174e2cda. The merge kept the loop record's stage reader beside the collision readers, and the shared pull metadata from #465; the collision-only cross-repository flag travels separately, so bad flag data can't reject a review row.
- **Not verified:** live GitHub and an installed window. Nothing to try by hand: it records, it doesn't act.

## Merge Danger

**Door:** two-way

**Blast Radius:** slot-history

New entries in machine-local wait history; grants, pickup, holds, tickets and merge approval are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

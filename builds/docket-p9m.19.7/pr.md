## Summary

Tickets: docket-p9m.19.7
Design: None: nothing a user sees changes.

**Stacked on #470: merge #470 first.** Until then this PR's diff also shows #470's collision report.

The collision report can now check predicted waits against real trial merges, because each verified launch is joined to the PR it published and to that PR's later head and base moves.

```diff
 scripts/collision_report.py
+  join: verified launch (loop.md) -> its publish stage -> later pins of the same PR URL
+  per launch: head, target, base SHA, timestamps; head_local / base_local (no fetch)
+  statuses: never_published (retired), not published by cutoff, missing usable pin, collision miss
 window pull refresh
+  appends head/target/base changes to $XDG_DATA_HOME/docket/pull-observations/<owner>/<repo>/<n>.jsonl
+  (evidence only; independent of capacity reads)
 grants, rank, merge policy, approval records, screens: unchanged
```

Exact publication bases need the publisher to record them: skills ticket sk-xr6.38 adds an optional `pull_pin` (`pull`, `head`, `target`, `base`) to the publish stage. Older stages keep an unknown base; a later window pin can feed a trial but never fills in the historical base.

## Evidence

- **Before:** the published-then-moved fixture joined zero launches; a retired launch had no `never_published` status; a lapsed grant borrowed a later launch.
- **After:** 12 report tests pass, including a CLI fixture that reads a damaged and a valid observation, runs Git's trial merge on the moved head (`conflict_after_blocker`), and leaves the source objects unchanged. 2 recorder tests pass, one feeding the real window refresh two GitHub responses without a wait-history file.
- Dry run on docket (2026-12-20 20:28–23:10 UTC): 13 launches with unknown publication bases, 16 not published by the cutoff; the three sampled pairs gave two `clean_after_blocker` and one `blocker_already_conflicts_with_tip`, from a legacy capacity pin.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at aae7127b (stacked on #470 at 62573800, base 40833877).
- **Not verified:** a live publish with `pull_pin` (waits on sk-xr6.38). Pins that change while the window is closed or between polls are missed.

## Merge Danger

**Door:** two-way

**Blast Radius:** collision-report

A new observation file per watched PR; the report only reads.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

## Summary

Tickets: docket-p9m.19.6
Design: None: nothing a user sees changes.

Each capacity read now records what the slot ranker saw, so the week-end collision report can count idle slot time and compare real grants with what the collision rule would have granted.

```diff
 capacity read (docket capacity, window slot poll)
   rank candidates, grant
+  snapshot: slots free before and after rank, occupants, grants,
+            candidates with target, verdict, rank, guarantee inputs, exclusion
+  unchanged since the last read -> extend the current run by a one-byte time delta
+  changed, >6 s gap, UTC rollover or 64 KiB run -> start a new row
+  keep today plus 13 days; prune older files on the first write of a new day
+  a failed write never blocks a grant
 collision report (scripts/collision report)
+  idle slot-seconds and coverage from the runs (v1 and v2 rows)
+  score-only reads: actual grants vs a rerun of the same admission ranker
```

Snapshots live beside `wait-history.jsonl`, outside slot-state replay, so grants, slot policy and merge policy are unchanged.

## Evidence

- **Before:** the collision fixture failed on three missing idle slot-seconds and a missing replacement grant; `capacity_history` found no run and an expired file still present.
- **After:** 19 collision-report tests (exact counts across sampling intervals, window clipping, downtime, malformed rows, enforced vs score-only coverage), 2 `capacity_history` tests (byte-for-byte run extension, retention at UTC rollover) and 58 CLI slot tests pass. Score-only grants stay the same while the counterfactual picks disjoint work.
- **Size, one synthetic day** (3 projects, 28,800 reads at 3 s, hourly grant changes):

| Format | Bytes per day | Rows | Warm replay |
| --- | ---: | ---: | ---: |
| Version 1 (first round) | 85,659,792 | 28,800 | 0.87–0.98 s |
| Version 2 (this PR) | 955,919 | 312 | 0.25–0.27 s |

  98.9% fewer bytes; hard cap 128 MiB a day, 1.75 GiB over 14 days.
- Gate (`scripts/gate.sh` with scratch HOME, XDG dirs and runtime, Herdr variables unset, no real `hc` on PATH) exit 0 at 42942453 after merging integration 333b2cb8, keeping #487's launch-to-PR reader beside this one.
- **Not verified:** a real sampling day; the live window's CPU cost. One integrated run hit a transient `objects/maintenance.lock` race in #487's retarget test, which passed on rerun.

## Merge Danger

**Door:** two-way

**Blast Radius:** telemetry

A new file per day under the docket data directory, up to 1.75 GiB in the worst case; history older than 14 days is deleted and unavailable to later reports.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

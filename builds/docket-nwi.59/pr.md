## Summary

Tickets: docket-nwi.59

`docket capacity --json` no longer reads a project's build checkouts one after another. Per project it ran about ten Git commands for each build checkout in sequence; docket alone has 89 such checkouts, which took 5.4 s of one thread. The checkouts are now read on up to 16 threads and folded back in checkout order, so the snapshot is the same as before. Two cheaper changes remove processes without changing results: untracked and hidden-file listings are one `ls-files` call, and a redundant first `HEAD` read is dropped because the closing `HEAD` check already covers it. A finished Git child is polled every 200 µs instead of 2 ms.

Where the time went (diagnosing-bugs, `projects(..)` per project, baseline, loaded machine): `facts` 20–260 ms, intents and roster about 1 ms, and `collision::snapshot` 6–500 ms for small projects but **6.8 s for docket**. Inside that snapshot, `worktree list`, `loop_records` and `reconcile` took about 12 ms. `build_roster` took 5.47 s for 89 builds, roughly 61 ms each. That is about 11 Git processes per checkout, run sequentially. Git processes: about 1,550 per `capacity` run.

A run shares one limit of `min(8, available_parallelism / 2)` concurrent Git checkout reads across all projects, so a `capacity` run never starts a process storm.

## Evidence

Same machine and state, load average about 15 (lighter than round 1). `ready --go` measured 0.40 s in the same session.

| Build | `capacity --json` wall | CPU (user+sys) |
| --- | --- | --- |
| main 89368c7 | 7.0–7.1 s | 7.8 s |
| main + this change | 5.3–5.5 s | 7.6 s |
| docket-nwi.57 branch (unmerged) | 2.7–2.9 s | 3.5 s |
| docket-nwi.57 + this change | 1.06–1.31 s | 3.5 s |

- Output diff, same state: `diff` printed nothing for main vs main + change, and for nwi.57 vs nwi.57 + change. Both outputs are 3,118 bytes.
- **Under 1 s: not reached, only approached** (1.06 s best, with the limit now at 8). On main alone the history read and the rank still take the rest. They belong to docket-nwi.57, which is not merged. The 8-way bound costs a little wall time against round 1's 16 threads (1.3–1.5 s at load 26–35 then; load was lower now, so the two are not directly comparable). That is the price of the owner's process-storm rule. Re-measure on a quiet machine with nwi.57 merged.
- New test `one_limit_bounds_the_reads_of_every_project`: six projects call `parallel_map` against one `Limit::new(3)` with 40 items each. Live workers peak between 2 and 3, never above 3, and return to 0. `parallel_map_keeps_the_order_of_its_items` still passes, now with a limit.
- `verify-slots`: passes (5 searches in 20.4 s, 3 lock tests).
- Final gate, once, from the main checkout: `closeout.py gate docket-nwi.59 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → `gates fix/docket-nwi.59-capacity-projects: ok`, passing HEAD `03d4df7c`. The gate command list recorded: that single `--gate` command.

## Merge Danger

**Door:** two-way

**Blast Radius:** slots


- Medium: capacity feeds grants. Inputs and fold order are unchanged; only how many checkout reads run at once.
- Process load: at most 8 checkout-read workers per run across all projects. Each project still has its own thread for facts and its first Git calls, and the history and forge reads are as before. Those were not in scope.
- Files touched: `crates/docket-core/src/slots/collision/git.rs` (shared with docket-nwi.60's directory; only `build_roster`, `build_files`, the new `Limit` and `parallel_map`) and `crates/docket-platform/src/checkout.rs` (one-line 200 µs poll, round 1).

🤖 Generated with [Claude Code](https://claude.com/claude-code)

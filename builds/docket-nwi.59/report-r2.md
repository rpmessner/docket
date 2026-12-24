## Summary

Round 2 of docket-nwi.59. `capacity` reads a project's build checkouts side by side. This round bounds that work per run, not per project. One shared limit of `min(8, available_parallelism / 2)` concurrent Git checkout reads (at least 1) covers every project in the run, so a run can no longer start more than that many checkout reads at once. The order-preserving fold is unchanged. The limit is a counting semaphore (`Limit`) in `crates/docket-core/src/slots/collision/git.rs`; each worker holds a permit only while it reads one checkout. On this 16-core machine the limit is 8, down from up to 16 per project.

Cause recap (round 1): `Machine::projects(..)` spent 5.47 s of docket's 6.8 s in `build_roster`, about 61 ms and 11 Git processes for each of 89 checkouts, read one after another.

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

- Medium: capacity feeds grants. Inputs and fold order are unchanged; only how many checkout reads run at once.
- Process load: at most 8 checkout-read workers per run across all projects. Each project still has its own thread for facts and its first Git calls, and the history and forge reads are as before. Those were not in scope.
- Files touched: `crates/docket-core/src/slots/collision/git.rs` (shared with docket-nwi.60's directory; only `build_roster`, `build_files`, the new `Limit` and `parallel_map`) and `crates/docket-platform/src/checkout.rs` (one-line 200 µs poll, round 1).

## Review notes

- Standards: clippy `-D warnings` clean (no `expect`, no unchecked arithmetic; poisoned locks recover). No new dependency.
- Spec: slot decisions and order unchanged (identical JSON on two stacks). The under-1-second goal is unverified on this loaded machine.
- Risk: the limit is process-wide (`LazyLock`), computed once; concurrent runs in one process share it, which is intended. A permit is released when a read ends, including when it panics (a panic is re-raised after the join). No deadlock: a worker holds one permit at a time and takes no other lock.
- Commits this round: `03d4df7c` (shared limit). Earlier: `27d2ef12`, `2fc40387`, round 1 clippy fix.
- Scratch worktree and binaries deleted. Gate terminal `t7tj` has exited.

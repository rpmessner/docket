## Summary

`docket capacity --json` no longer reads a project's build checkouts one after another. Per project it ran about ten Git commands for each build checkout in sequence; docket alone has 89 such checkouts, which took 5.4 s of one thread. The checkouts are now read on up to 16 threads and folded back in checkout order, so the snapshot is the same as before. Two cheaper changes remove processes without changing results: untracked and hidden-file listings are one `ls-files` call, and a redundant first `HEAD` read is dropped because the closing `HEAD` check already covers it. A finished Git child is polled every 200 µs instead of 2 ms.

Where the time went (diagnosing-bugs, `projects(..)` per project, baseline, loaded machine): `facts` 20–260 ms, intents and roster about 1 ms, and `collision::snapshot` 6–500 ms for small projects but **6.8 s for docket**. Inside that snapshot, `worktree list`, `loop_records` and `reconcile` took about 12 ms. `build_roster` took 5.47 s for 89 builds, roughly 61 ms each. That is about 11 Git processes per checkout, run sequentially. Git processes: about 1,550 per `capacity` run.

## Evidence

Same machine and state, load average 19–35 throughout (other builds running). `ready --go` is the yardstick: it measured 3.0 s here against about 0.5 s on a quiet machine in the ticket.

| Build | `capacity --json` wall | CPU (user+sys) |
| --- | --- | --- |
| main 89368c7 | 7.9–8.7 s | 9.1 s |
| main + this change | 5.9–6.2 s | 9.0 s |
| docket-nwi.57 branch (unmerged; history read) | 3.3–3.9 s | 4.2–4.4 s |
| docket-nwi.57 + this change | 1.3–1.5 s, 2.2 s once at load 35 | 4.4–4.6 s |

- `projects(..)` itself went from about 5.5–6.8 s to 0.54–0.7 s.
- On main alone the rest of the time is the history read (2.6 s) and the rank (2.4 s), which docket-nwi.57 fixes and which is not merged to `origin/main`. The 1 s target cannot be met without it. I measured with nwi.57 and this change cherry-picked in a throwaway worktree, since removed.
- I could not get under 1 s here. The machine is saturated (load 19–35 on 16 cores) and the run needs about 4.5 CPU-seconds. At 16 cores that is about 0.3 s of work. **The under-1-second check needs a re-measure on a quiet machine with nwi.57 merged.**
- Output diff, before and after on the same state, both stacks: `diff before.json after.json` printed nothing (identical) for main vs main + change, and for nwi.57 vs nwi.57 + change.
- Tests added in `collision/git.rs`: `parallel_map_keeps_the_order_of_its_items`; `each_worktree_keeps_its_own_ticket_and_files` (five worktrees on five tickets, each with its own dirty file; an assume-unchanged file makes that checkout incomplete and not clean).
- `verify-slots`: passes (5 searches in 30.5 s, 3 lock tests).
- Final gate, run once from the main checkout: `closeout.py gate docket-nwi.59 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → `gates fix/docket-nwi.59-capacity-projects: ok`, at HEAD `4684076f`. An earlier run failed `clippy::expect_used` on the thread join; fixed in that commit.

## Merge Danger

- Medium: capacity feeds grants. The collision snapshot's inputs are the same. Only the order of Git work changes, and results are folded in worktree order, so `launch_checkouts` order and the footprint union match the sequential read.
- Up to 16 Git processes per project run at once, on top of the existing one thread per project.
- `crates/docket-core/src/slots/collision/git.rs` is the shared file. docket-nwi.60 works in `crates/docket-core/src/slots/`, so a merge conflict there is possible; `build_roster` and `build_files` are the only functions touched. `crates/docket-platform/src/checkout.rs` has a one-line poll change.
- Landed check now tests the loop record before spawning the tip ancestry check; the boolean is the same.

## Review notes

- Standards: no new dependency; `unwrap_or_else(resume_unwind)` keeps panics visible; clippy `-D warnings` clean on core and platform.
- Spec: slot decisions and order unchanged (identical JSON, tests above). Not met: the under-1-second figure, because of machine load and the unmerged nwi.57 history read (see Evidence).
- Risk: persistence and wire formats untouched. Concurrency: workers share only read-only data; `ls-files -v --cached --others` output has one 16 MiB cap instead of two; over the cap the checkout reads as incomplete, which is the conservative side.
- Unverified: timing on a quiet machine. An idle-machine run was not possible during this build.
- Files touched: `crates/docket-core/src/slots/collision/git.rs`, `crates/docket-platform/src/checkout.rs`.
- Commits: `27d2ef12` parallel read; `2fc40387` one `ls-files` call; `4684076f` clippy fix.
- Scratch copies deleted. Test terminals: none left (gate terminals `t7t8` and `t7tb` have exited).

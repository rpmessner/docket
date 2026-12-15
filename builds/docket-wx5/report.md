# docket-wx5: card pictures

Branch `fix/docket-wx5-fast-pictures` in `/home/rpmessner/dev/utils/docket-fastpics`. Base `c2ec924e8316dff29ef890cbcac38eb87303b69b`.

- `bebb9a27578e83162fb361c779e6a681eb76fe39` — parallel card loading, cache and local Git reads, tests.
- `7a7825cb26ed56306005eb0c6815857ac4d36eef` — keep query text out of raw commit detection, regression test.

## Measurements

16 distinct pinned URLs, fake `gh` sleeping 400 ms per call and serving the same tiny valid PNG. Timed until all 16 decoded, not GUI painting or live GitHub. Before: the original sequential `load` loop. After: concurrent calls with the production six-slot queue and `load`. Reopen reads disk, not the decoded memory cache.

| Version | Cold | Cold calls | Second open | Second calls |
|---|---:|---:|---:|---:|
| Before | 6.4718 s | 16 | 1.41 ms, immediate | 0 |
| After | 1.2125 s | 16 | 0.49 ms, files aged to Unix epoch | 0 |

The old cache already worked for an immediate reopen. The new one still works after an hour for full commit IDs. `sixteen_pictures` repeats the aged-cache check. The separate headless GPUI test `reopening_a_question_reuses_decoded_images_without_disk_or_gh` discards the review, moves the cache away and disables `gh`; all image pointers match on reopening.

## Changes

Questions and pulls share six slots. Waiting clicks and retries go first, then visible tiles, then FIFO. Slots settle individually. Replacing the card drops its tasks; original request identity still guards completion. The process retains up to 64 pinned successes or 128 MiB of decoded pixels, whichever comes first, least recently used first. Disk entries retain the full-address prefix and the existing format. Non-pinned addresses retain the hour limit. On writes, prune oldest cache files over 500 MB.

Matching configured GitHub checkouts can serve exact committed regular blobs from the shared Git object database. Git replacement objects and lazy fetch are disabled. Missing commits, unsafe or different paths and nonmatching repositories fall back to the existing GitHub request. No new origins, limits, dependencies, approval transitions or visible controls.

## Review against base

### Standards

No open findings. Existing picture machines still decide loading, failure, retry and pick eligibility. Queue admission is a concurrency primitive; work stays outside the machines. No protected files or lint exceptions changed.

### Spec

Fixed an expiry edge case in `pulls/forge/image.rs` (`pinned`): a raw URL could contain a commit-looking segment in its query. `only_full_commit_paths_are_immutable` failed before the fix and passed afterward. No open findings. Timing is a controlled loader measurement, not a guarantee for arbitrary network latency or large-image decoding.

### Risk

No open findings. The critical fact is that completion order cannot authorize a stale or incomplete option. Level 4, tested with real concurrent jobs in reverse completion order including one failed image, plus a fresh request for the same URLs. Also checked cancellation, priority, the sibling-worktree commit with a truncated working file, wrong repo/path/commit fallback, cache pruning and existing headless pull interactions. Gate output includes:

```
test questions::design::tests::pictured_options_must_load_before_pick ... ok
test questions::design::tests::stale_completion_cannot_enable_even_the_same_urls ... ok
test pulls::images::tests::only_the_matching_commit_and_path_can_bypass_github ... ok
test pulls::images::tests::sixteen_pictures ... ok
```

No review axes declined. Live GitHub and the owner's window were not exercised. No scratch terminals or windows started.

## Verification and handoff

16 focused tests passed. `git diff --check` clean. Main checkout `docket check`: valid, no errors; 34 unrelated warnings, none for wx5. The worktree's pre-existing untracked `tickets/docket-wx5.md` was left untouched. No remaining build work. Publication and ticket close belong to the coordinator.

Final `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited 0. Full log `/tmp/docket-wx5-gate.txt`. Selected final output:

```
test result: ok. 357 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 26.71s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
test tests::platform_names_stay_in_platform ... ok
text guard ok (652 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.301s

OK
```

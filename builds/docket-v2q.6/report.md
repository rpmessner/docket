# docket-v2q.6 — Far grid clicks

## Cause and fix

PR 305 opened a far picture through `open_far_image`, which selects the source gallery. PR 318 gave loaded Lettered grid pictures a separate preview that called `show_design` directly. On a far tab that call needs an already selected gallery, so the first click left the grid on screen. This was a product bug, separate from the stale Pick Bars test label.

- `455abc5f1551167f28a015d2272d5cdd7af949f3` cherry-picks afe326b8: extract the missing-picture cell to meet the line limit.
- `002a2829fb014407de51c2f868df268baa93d3d9` shares the existing tile click listener with grid previews. Local pictures still call `show_design`. The regression test checks the viewer and paired Bars option and clicks Pick B.

## Evidence

Before the fix, the GPUI mouse click on Wind/Bars-after.png at 658 left the grid visible (`missing Paired`). Afterward, `far_named_grid` passed at 658 and 1198: Image viewer → Paired → Shared Before and After · Vertical bars with hourly intervals → Close → Pick B → Sent. All 14 design input tests passed. This used fixture-backed machine data, not a live second machine.

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 at 002a2829. Final results:

```text
test input_tests::design::grid::far_named_grid ... ok
test result: ok. 669 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 159.08s
advisories ok, bans ok, licenses ok, sources ok
text guard ok (1118 tests, 0 expectations)
Ran 10 tests in 0.272s
OK
Ran 29 tests in 0.072s
OK
```

Main checkout `docket check`: valid, no errors, five unrelated claimed-ticket warnings.

## Review notes

Against ac1b6f240e9329a94e3ca6212b2882e5fe418512:

- Standards: no findings. The shared private listener reuses the existing routing; no lint exceptions or new state.
- Spec: no findings. The real preview click now opens the far gallery. Lettered styling and local routing are unchanged.
- Risk: no persistence, wire, public API, shared configuration or concurrency changes. Local grid and non-grid input tests passed.

Ready. Clean worktree, no remaining build work, no scratch terminals or windows. Publication stays with the coordinator.

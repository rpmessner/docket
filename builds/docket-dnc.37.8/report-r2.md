# docket-dnc.37.8 round 2

`983caf349ffd9c777d09256f33f9b1046587d2f4` on `dde7b2c`, no push. No tracked changes left. The coordinator's untracked worktree `builds/` is untouched.

Reproduced wake.rs:911. The fixture left the one-epic Graph on Map, added another epic and switched Board → Graph as a substitute for a fresh open. Decision 40 now correctly restores Map. The test now uses separate fresh 1, 2 and 20 epic sessions and tests resume independently. Map parks no diagram ID. Focus parks its ID and keeps the camera. A new narrow-mode test also exposed lost Tab navigation after return: the desk held fallback focus with no divider to forward Tab. Graph now accepts that fallback without taking focus from other controls.

| Action | Result |
| --- | --- |
| First open | 1–2 pages: first graph. 3+: All, top. Explicit ID wins. |
| Return after tab change, even with hidden reload | Same Map filter and offset, or same Focus ID, zoom and pan with its return map preserved. |
| Reselect active Graph | From either mode, All at the top of Map, even with 1–2 pages. |

README and decision 41 updated; decision 40 and `pane_pulls.rs` unchanged. Filters now use Board's `Theme::filter` outline, not the filled action treatment. Captures in `evidence/r2-{rail,tram}-{480,658,1014,1198}.png` show 20 epics and the two-epic map after reselecting Graph. [Cross-blocked on return](evidence/r2-filter-return-658.png) shows the non-default selection. Checked split and narrow: selected border and text use accent, no filled accent or overlap. Silent workspace 15 scratch windows closed. Only PID 3182468 remained, runtime `/run/user/1000`, not my isolated runtime.

## Try it

Filter Active, scroll, change to Board, reload, return to Graph. Click a tile, zoom, switch tabs and return again. Epic map restores the filtered scroll. Click Graph again to reset. Live scratch CLI at 658 verified Cross-blocked through Board → Graph, then test-3 at 110% and pan `[18710,4310]` through Board → Graph, then reselect → map/all. Rendered `wake::epic_map` exercises Map → Focus → Map with hidden reloads, nonzero offset, changed zoom, keyboard and reset at 1198/658/480. All four `pane_pulls` tests and `graph_batch` passed.

`RUST_TEST_THREADS=4 scripts/gate.sh` exit 0, 253 window tests passed. `git diff dde7b2c...HEAD --check` clean. `docket check` valid, existing stale Go warning on docket-b1n.

```
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (418 tests, 0 expectations)
Ran 10 tests in 0.242s
OK
```

# docket-dnc.37.10 — round 2

Merged `2da1015206a2d5bdc592a6b3d8db8ce732cb1128` into `feat/docket-dnc.37.10-board-map` at `74e2da3d614062485a832d6c5f7a9b197cf7c3ba`. Clean worktree, `git diff 2da1015...HEAD --check` clean. No push, PR or ticket edits. Staged separately. Plain `git commit` timed out waiting for the interactive editor; `GIT_EDITOR=true git commit` accepted Git's prepared message with hooks enabled.

## Behavior and integration

`overview.rs` contains the only Map/Focus table. Both modes can follow a visible destination (save origin and reveal its tile) or a hidden one (save and focus it). BackMap and BackFocus restore the saved origin, including scroll, expansion and camera. Opening a tile or changing filter clears link history, as does returning from Focus to the map. The table test checks each pair and its effects, including refused Return from Map.

**Board tiles do not show links.** Needs, +N and Back stay on Graph. Switching to Board after following a visible link preserves the highlighted tile; after following a hidden link it shows the destination's Board rows even though the filter excludes it. Switch straight back to Graph and Back or Escape still retraces the link. Escape in Board focus returns to the filtered map and ends the trip. `wake::board_after_graph_link` exercises both paths at 658 and 1198.

Graph and Board borrow the same non-Copy Summary type and use the same outside-blocker scan. The project picker, All projects, coordinator roles and updated test isolation merged. The new rendered tests run through `wake::isolated` and `Session::sized` using the merged Herdr isolation fixtures. Decision 46 follows 45. `Shell::current_selection` extracted to keep `state` below 100 lines.

## Evidence

- [20 epics, 1198](evidence/r2-rail-1198.png) · [658](evidence/r2-rail-658.png). [Two epics, 1198](evidence/r2-tram-1198.png) · [658](evidence/r2-tram-658.png).
- [Focus, 1198](evidence/r2-focus-1198.png) · [658](evidence/r2-focus-658.png). [After Graph link, 1198](evidence/r2-highlight-1198.png) · [658](evidence/r2-highlight-658.png).
- Picker and coordinator status visible without covering the Board controls. All three active projects above the fold; linked tile outlined, no Needs line on Board. Both widths verified with the merged CLI: follow test-3 → test-1.1, Board map highlighted test-1, Graph Back highlighted test-3, `ui send all-projects` reported true. Workspace 15 scratch windows closed. Only PID 4079984 remained at `/run/user/1000`, not the scratch runtime.
- `RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. 269 window tests passed, including **unchanged** `wake::epic_links` and `wake::scrolled_epic_links`, `wake::epic_map`, `board_map`, `board_finished_and_unassigned`, `board_after_graph_link`, `graph_batch`, `twenty_projects`, `coordinator_controls`, all four `pane_pulls`, reader and divider tests. Core lane comparison and overview table passed. `docket check` valid, warnings for stale Go on docket-b1n and docket-dnc.42 and deprecated coordinator configuration.

```
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (447 tests, 0 expectations)
Ran 10 tests in 0.264s
OK
```

## Try it

In Graph, follow a local Needs link with All selected. Switch to Board and look for the outlined destination. Switch back and choose Back. Now filter Cross-blocked and follow a link to an Active epic. Board shows that epic's rows; Escape returns to Cross-blocked. Click Board again to reset to All.

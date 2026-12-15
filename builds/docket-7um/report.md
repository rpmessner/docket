# docket-7um — Window history

Branch `fix/docket-7um-mouse-history`, based on `5cbda1c0f0e9ccdd28918cae932bd92ba20fa59a`.

- `8aba2048c7e5e86a49db7949b56a3e67da21de47` records map and combined-scope changes, restores view state, captures side buttons at window scope and adds rendered tests and spec.
- `84a309a06a7975ec0299474505df3bfe8b6c93f8` skips stale Board targets and clears graph selection independently of Graph tab reset.

- `36314a8349cef70e0f5f529c05357ed6a26972f3` merges the fetched integration tip `adba5099008060403afbdafd38f49d23fab1415a` into the build branch. Kept both sets of tests in `input_tests/wake.rs` and fixed map restoration with Graph-first navigation.

Worktree clean. No push, PR, install or ticket closure. Integration advanced again during the build (Timeline PR #119, `dd290fb`); this gate covers `adba509` plus the history branch, not those later four commits.

## Round 2 — Graph-first interaction

Opening Graph adds one focused visit. Reselecting that graph adds none and leaves Forward intact. Epic map adds one more visit. Back returns to the focused graph, Forward to the map. On a multi-epic map, Escape **adds a visit**: it changes the displayed place from map to focus even though that graph appeared earlier. Back then shows the map again. Escape after Back also drops the old forward branch.

The new rendered `graph_first_history` test failed after the textual merge: Graph A → map → B → Back → Escape showed B instead of A. A map now remembers its backing epic by ID, not diagram index, plus the parked epic, Board-only flag and Board return mode. History restores those explicitly, without relying on tab reset. The test covers zoom and Board return too. `board_finished_and_unassigned` checks that Back restores No project without losing the last real graph. Both sibling Graph tests and history tests pass: 26 focused, 0 failures.

## Before → after

The table describes distinct destinations, not clicks on an unchanged place. Before is from code tracing and the red/green GPUI tests, not a hardware run.

| Navigation | Before | After |
|---|---|---|
| Ticket tab | Yes | Yes |
| Decision tab | Yes in one project | Yes, including All projects |
| Project to project | Yes | Yes |
| Enter/leave All projects, select a combined row | No | Yes, retaining the ticket project |
| Board or Graph epic map filter | No | Yes |
| Map → epic, epic → map | No independent visit | Yes in both directions |
| Previous/next epic | Yes, restoration could lose focus | Yes, with focused ID and camera |
| Follow a graph blocker / return to origin | No independent visit | Yes when the destination changes |
| Open/close ticket | Yes, underlying map/focus not reliable | Yes, including from graph |
| Open question | Yes in one project | Yes in either scope |
| Drawer document and return | Yes | Yes |
| Steps link preview and return | No | Yes |
| Scroll, pan, zoom, typed search | No; map offset and List search not frozen per visit | No; restored per visit |
| Back then a new visit | Dropped forward only for recorded visits | Drops forward for all distinct visits |

`move_graph` bypassed visit capture, `entry` excluded All projects, and the project picker occluded the root mouse handler. The history state machine now distinguishes SamePlace from Visit; only a Visit branches. Mouse and keyboard use the same travel path. The merged Graph-first policy leaves an already focused Graph unchanged on reselect.

## Evidence

Rendered GPUI `MouseButton::Navigate` down/up events over graph card, ticket tile, drawer document, decision tab, project bar and picker. Red: Back got focus instead of map, stayed in All projects, and stayed on List behind the picker. Green: 21 focused tests passed, including combined question routing, per-visit search, scrolled map, zoom and pan, epic stepping, reader selection, branch truncation and existing non-replay tests. The full gate includes the final review changes.

`docket check` in the main checkout: valid, no errors; stale Go warnings for docket-b1n and docket-dnc.42. Commit hook also reported docket-dnc.37.24 claimed with nothing running. `git diff --check` clean.

## Review against 5cbda1c0

- Standards: fixed the two focused Clippy findings (import placement and assertion). Existing machine and TABLE tests cover no-op vs append/truncate. No protected file edits or lint exemptions. No open findings.
- Spec: fixed the picker swallowing Back, validation of a combined question against the wrong project, stale Board targets and reliance on reset clearing the selected card. No open findings in owned scope.
- Risk: no persistence, wire, public API, shared config or concurrency changes. History restores UI data, not owner actions. Existing Go and backlog non-replay tests passed. Graph-first integration verified against adba509. Later Timeline changes were not included.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited **0** (t1j7, one round-2 run). Selected output:

```text
test result: ok. 279 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.74s
advisories ok, bans ok, licenses ok, sources ok
test tests::platform_names_stay_in_platform ... ok
text guard ok (465 tests, 0 expectations)
Ran 10 tests in 0.266s
OK
```

Scratch command terminals, all exited: t1hc, t1hd, t1hg, t1hj, t1hk, t1hp, t1hq, t1hr, t1hs, t1ht, t1hw, t1hy; round 2: t1j4, t1j6, t1j7. No scratch desktop windows started or left open.

## Try it

Use the coordinator's integrated native window. No browser preview, unit, URL, database, seed, walkthrough or video applies.

1. Start on Board in a project with at least three epic graphs. Click Graph. Note the focused epic A and zoom in. Click Graph again. Back should go straight to Board; Forward should restore A at that zoom.
2. Click **Epic map**. Back should show A; Forward should show the map. Press Escape: A returns. Back should show the map again.
3. Choose a different filter with results, scroll if possible and open a different epic B. Back should restore the filtered map at the saved offset. Escape should restore A, not B. Forward should do nothing because Escape branched.
4. Back to the map, open B, zoom and click a ticket. Back over the drawer should show B at that zoom with no selected ticket. Back over the graph should show the filtered map. Forward twice should show B, then the ticket.
5. Close the ticket, click Epic map, switch projects and choose All projects. Back should show the second project alone, Back again the first project's map. Forward should show the second project. Click a different ticket tab. Forward should now do nothing.

## Not verified

Real side buttons on the owner's desktop were not exercised. Per t1fx, rendered GPUI events only; no virtual devices, native scratch session or desktop captures. Owner hardware check and coordinator integration remain.

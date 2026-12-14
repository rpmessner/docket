# docket-dnc.37.24 — Graph opens on the graph

Ready for coordinator verification. Branch `fix/docket-dnc.37.24-graph-opens-on-graph`, base `9adb8efd5a7836232d91c2254630eb1e0a09f409`, commits `a06f20d` and `850d33b`. Both commits passed hooks. No push, install, PR or ticket closure.

Graph inherited Board's map at startup, and a second click replaced the viewport with a new map. Graph now opens the last focused epic for this repo, otherwise the first unfinished epic in map group order, otherwise the first epic. Reselecting a visible graph leaves the camera and epic alone. **Epic map** keeps its existing label; Escape or clicking Graph from the map brings the graph back without fitting it again. Needs-link returns still take precedence on Escape. Updated decisions 40, 41 and 46.

**Shared:** focused epic ID, map filter and map scroll in the repo's window state. **Separate:** with 3+ Graph pages, Board starts on tiles and remembers map vs focused rows; Graph opens focused even if Board shows tiles. Board re-click still resets its map to All at the top. Board's No project tile does not replace the last real graph. Needs trips keep the linked destination on Board. With 1–2 pages the initial views and map behaviour remain as before; the no-reset rule for an already visible graph applies at every size. No new persistence. Arrow order and mouse history unchanged.

## Evidence

- Reproduced using a made-up five-epic repo. Before the fix the state test got Map instead of Focus and the rendered test got no epic instead of `test-1`. Afterward `input_tests::wake::graph_first` checks visible `test-1.1` and `test-1.2`, their directed edge, zoomed reselection, map/Escape and Board/Graph round trips at 658 and 1198. Inspected both image pairs: tiles before, two nodes and an arrow after.
- [658 before](evidence/before/graph-658.png) · [658 after](evidence/after/graph-658.png) · [1198 before](evidence/before/graph-1198.png) · [1198 after](evidence/after/graph-1198.png)
- Focused suite: 40 passed, including history. After review edits: 6 focused tests passed. `docket check` in main valid; stale Go warnings for docket-b1n and docket-dnc.42. Commit hooks also noted docket-4bo.6 claimed with nothing running.
- Offscreen GPUI captures only. No live scratch window; checked Hyprland, no scratch runtime. Terminals t1h5, t1h7, t1hf all exited normally. No terminal removed.

## Standards

Important, fixed: Board restoration in `overview.rs` assigned the mode directly. `850d33b` routes both restore destinations and Graph reselection through the state-machine tables, with TABLE and round-trip tests. No open findings.

## Spec

Important, fixed during build: selecting **No project** discarded the previous graph. Reproduced `test-1` instead of `test-2`; `board_finished_and_unassigned` now passes with the last graph. No outstanding acceptance gaps. Mouse history changes excluded per docket-7um.

## Risk

The shared viewport must keep a real epic ID even on tiles and across hidden reloads. Map, Board, link-return, reload, camera and history tests passed. No changes to persistence, wire formats, public APIs, shared config or concurrency. No open findings.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited **0** at `850d33b`. [Full output](evidence/gate.log). Window: 272 passed, 0 failed. Final checks:

```text
advisories ok, bans ok, licenses ok, sources ok
test tests::platform_names_stay_in_platform ... ok
text guard ok (456 tests, 0 expectations)
Ran 10 tests in 0.264s
OK
```

## Try it

After coordinator install, open a repo with three or more epics. Click **Graph**: expect ticket nodes immediately and arrows where dependencies exist. Choose another epic via **Epic map**, zoom, and click **Graph** again. The epic and zoom should stay put. Click **Epic map** then Escape without picking anything: expect the same graph and zoom. Switch to **Board**: if you left Board on tiles, it should still show tiles. Click **Graph** to resume the graph.

Native window only; no browser preview, database, walkthrough or recording applies. Not verified in the owner's installed window. Remaining work: coordinator integration, install and owner trial.

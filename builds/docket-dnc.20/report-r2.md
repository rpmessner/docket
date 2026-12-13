# docket-dnc.20 — fix round 1

Branch `feat/docket-dnc.20-log-fixes` from `4c49f6d` (merged PR #29). Clean, not pushed.

- `2055b11d7edac93874546b8e3e49f24e0e228946` — click targets, pan and wheel summaries, headless dispatch tests
- `8aa1a7907dda4219dd90ac88dd58b80b4705f141` — `ui events --summary`, help, skill and CLI test

## Diagnosis and changes

The original session (PID 1378431) had 15 navigation records with `source=click`, not `window`, and all four `drag_end` records had a pan array. The coordinator confirmed the source filter hid those transitions. Do not filter the log to `source=window` to read a session. No new duplicate transition was needed.

- A handled click now logs the actual ID, repo name or visible control name as `hit`, then its navigation record with the same target. Graph and board clicks use the same pointer helper; both it and `send` use `Shell::transition`. A miss has a null hit. The summary uses navigation for hits, and the click itself for misses.
- A pan produces Press on the first real drag and one `drag_end` with signed `delta` in logical pixels and the resulting `pan` in hundredths of a pixel. No per-move or redundant release records. Graph clicks don't need separate gesture records.
- GPUI still applies each wheel tick. After 150 ms of quiet, scroll writes one summed delta and final pointer position. Graph wheel zoom writes just one `zoom` with those fields and final percent and pan, not scroll + navigation + zoom per tick. An intervening action flushes pending activity first. Explicit `send zoom` still has its navigation and zoom records.
- `docket ui events --summary [--since TIME] [--follow]` prints ordered lines with Unix ms, PID, repo, source and action. It omits duplicate hits, intermediate gesture steps, successful zoom navigation and resize noise. Plain `events` still returns JSONL. Additional fields are optional when reading older logs. Existing on-disk ticks were not rewritten or retroactively grouped.

## Tests and review

Before edits the four headless GPUI tests failed on the old hit/target labels, five gesture rows for a three-move pan, two separate 12 px scrolls, and four zoom records instead of two. The summary test failed on missing help. After the fixes:

- `env -u WAYLAND_DISPLAY -u DISPLAY cargo test --locked -p docket-window input_tests`: 4 passed. Real GPUI dispatch checked seven ordered click/navigation pairs (board card, Close, repo, Graph, graph card, Questions, Board), a [30,15] drag with pan equal to state, a 24 px scroll ending at [230,350], and two wheel bursts ending at 130% and 140% with matching pan, no per-tick navigation or scroll duplicates.
- `cargo test -p docket-cli --no-default-features --locked`: 51 passed. The socket-based summary test covers older lines, a miss, and `--since` forwarding.
- Standards: no new dependencies or protected config edits. The gesture and navigation machines still drive the view. Spec: tests exercise the pointer path, not logger calls. Risk: replacing a timer cancels the previous GPUI task; tested across the original deadline. Buffered activity can be lost on a forced process kill within the 150 ms gap. Older logs remain readable. No changes to tickets or the installed window.
- `docket check` valid, both commit hooks passed. `scripts/gate.sh` exit 0, 98 Rust tests including doctests, zero failures or warnings. Tail:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 5 crates)
text guard ok (96 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.228s

OK
```

## Live check

Launched this build in isolated runtime/state/config directories, drove only PID 1393502 with the CLI-only binary, then closed it by PID. Each `send` reply matched a separate `state` byte for byte. Commands: board, select docket-dnc.20, close, graph, select docket-dnc.8, zoom in, board. Screens: Dashboard → Reading → Dashboard → Graph (47%) → Graph (selected) → Graph (57%) → Dashboard. `ui events --summary` printed:

```text
1797144139989 [1393502 docket-eyes window] switch to docket-eyes
1797144147118 [1393502 docket-eyes send] show Board
1797144147133 [1393502 docket-eyes send] open docket-dnc.20
1797144147181 [1393502 docket-eyes send] close drawer
1797144147199 [1393502 docket-eyes send] show Graph docket-dnc
1797144147244 [1393502 docket-eyes send] toggle docket-dnc.8
1797144147261 [1393502 docket-eyes send] zoom 57%; pan [-2503, -2745]
1797144147289 [1393502 docket-eyes send] show Board
```

No remaining build tasks. Coordinator owns publication and any new user-session readback.

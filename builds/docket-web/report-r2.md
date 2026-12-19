# docket-web — build report (r2)

Status: **complete for the build; Mac check still open**. Code, tests and the locked gate pass at `a3f2dd6f` (tip `453743d6` merged). The hovered-card copy icon now shows, in the harness and in a real window under a real pointer. Not reviewed on macOS.

## Update (second round)

- Merged integration tip `453743d6` (PR 368) in `e6b014bd`.
- Keyboard highlight keeps revealing the copy icon. The reveal now follows highlight, hover or focus (`Overview::selected`), and the group hover stays as a fallback. Test: `overview::tests::copy_reveal_follows_highlight_hover_and_focus`.
- Hover copy icon: the product failed, not the harness. The reveal depended on GPUI group hover alone. Proof in a headless sway (own XDG dirs, made-up repo, wlr virtual pointer, no click on the card): before the fix the hovered Active card showed no copy icon. After the fix, `docket ui shot` showed the copy icon inline on `harb-1` under the same pointer. Sway, its window and the scratch `docket ui` are killed; the owner's window was not touched.
- Captures regenerated: `before` at `453743d6`, `after` at `a3f2dd6f`. Each is verified by md5 to differ. A first `after` run reused a base binary (cargo shares the artifact between the base copy and the worktree); forcing a rebuild fixed it.
- Gate: `gates fix/docket-web-card-wrap: ok` at `a3f2dd6f`.

## Summary

- Branch `fix/docket-web-card-wrap`, merged with integration tip `b092a32d` (PR 367) in `09f804eb`.
- Commits: `f8f5c37a` (fix), `8b3d1cfa` (capture harness), `20a70d21` (clippy), `a3f2dd6f` (copy reveal from state).
- Close confirmation wraps inside its card (`Shell::finished_controls`, `min_w_0` box); Confirm and Cancel sit below it.
- Graph epic cards (`graph/map.rs` `graph_tile`):
  - Active: ID and copy icon on the counts line, counts joined with ` · `.
  - Finished: count `(n)` top-aligned to the title's first line; ID under the title.
  - Long Finished titles wrap in full.
- Copy control is a compact icon (`number.rs` `Presentation::Tile`, `tile_copy`). The tile group reveals it instead of the old per-tile reveal row.
- Column floors (`overview.rs` `columns`): 1 column below 600 px, 2 from 600, 3 from 900, 4 from 1200. Board unchanged (1 column).

## Evidence

Five pictured views, each as a whole-window `Request::Shot`, rendered in-process by `input_tests/docket_web_shots.rs`. The approved state is set with `edit_go` on the temp-dir fixture; no Go files are written to disk.

Run: `DOCKET_WEB_SHOTS=<dir> DOCKET_WEB_PREFIX=before|after cargo test -p docket-window --lib docket_web_shots`.

- Before: integration tip `b092a32d`, no product change. After: `20a70d21`.
- Files in `builds/docket-web/evidence/`: `before-*.png`, `after-*.png`, and `manifest.json` with the five `docket-web/<view>` entries.
- Before vs after, `graph-map-1198-narrow-dark`:
  - Before: "Close epic? Undo reopens without restoring a" runs past the card edge and is cut off. The ID and "Copy number" drop to their own line.
  - After: the confirmation wraps inside the card, Confirm and Cancel sit below it, the ID is inline on the counts line, and the card is one column.
- The other four views show the same fixes.

Tests:
- New bounds test `input_tests::finished::graph_card_text_stays_inside_card_in_narrow_panes`, at pane widths 536, 658 and 767. It failed first (confirmation text 292 px in a 246 px card) and passes now. It also checks the long Finished title and the Confirm/Cancel buttons against the card bounds.
- `input_tests::finished`: 5 passed.
- Full `docket-window` lib suite before the merge: 793 passed.

## Review notes

Standards (`code-review`, run in this session, no subagents):
- Fixed: two clippy errors at the first gate (`as` cast in the test; `Number::render` over 100 lines). Fixed in `20a70d21`.
- Fixed: capture fixture function over 100 lines.
- Fixed: a keyboard-highlighted epic reveals its copy icon again (see Update).

Spec (against the approved Wrap picture):
- Met: confirmation wraps inside the card; Confirm and Cancel below; Active ID inline with counts; Finished count top-aligned; column floors; no title cut by the card's bottom in the harness.
- Fixed: the hovered Active card now shows its copy icon in the harness and in the real window (see Update). The tile's own hover border does not change in either run; the approved picture does not show a border change either.
- Not verified: Board horizontal scroll and the title cut by the card's bottom on `work_mac` (the owner's report). Those did not reproduce on Linux. Our change removes the confirmation overflow, which is one source. The Mac check is still needed.

Risk: no persistence, wire, public API or shared-config change. The only shared surface is the `columns` breakpoints, which also apply to All-projects Graph. Board uses its own 1-column path.

## Remaining work

1. Coordinator: Mac check of the Board and Graph cards at narrow widths (owner's report).

## Gate

`flock .../gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-web --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` (run from the main checkout):

- Result: `check_gate docket-web: ok`, `gates fix/docket-web-card-wrap: ok`, exit 0.
- Passing HEAD: `a3f2dd6f`.
- Gate sequence in `scripts/gate.sh`: `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --all-features --locked` with warnings denied; `cargo test --workspace --locked`; `cargo deny --locked check`; `lint_floor.py`; `guard-text.sh`; the Python unit tests.

## Try it

- Preview unit, owner and URL: none. Desktop window, not a registered app. No `devserve` or `walkthrough`. Browser checks: none, per the brief.
- Walkthrough JSON: not produced.
- Recording: not produced. The live-window check ran in headless sway (scratch repo at `/tmp/dhw/repo/harbor`, its own XDG dirs), now killed. It did not touch the owner's window.
- Captures: `builds/docket-web/evidence/before-*.png`, `after-*.png`, `manifest.json`. The capture command is in the Evidence section.

## Scratch windows and child sessions

- Headless sway (`/tmp/dhw/sway.conf`), scratch `docket ui` (pid 2811995) and the move-only virtual pointer: started by me, killed. Verified: no `sway -c`, `docket-new` or `vmove` process remains.
- No `hc` terminals were created and none need killing.
- A fixture write with Go marks was refused by the house guard and not retried. Coordinator's decision (d) replaced it with the in-process fixture.

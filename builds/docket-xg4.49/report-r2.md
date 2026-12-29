# docket-xg4.49 report (round 2): two-line withdrawn row

## What changed
In a split Answered side panel under 500 px (`decision_width() < 500`, the same cut the answered rows' `roomy` uses), a withdrawn row is now two lines: the title (14 px medium, one line, cut with an ellipsis) with the chevron at the right, then ticket, Withdrawn pill and date. Short titles use the same shape. The wide layout and the expanded detail are untouched.

Files: `crates/docket-window/src/answered/withdrawn.rs` (row layout, `chevron` helper) and `crates/docket-window/src/input_tests/answered.rs` (one new test). Commits: `5459ce23` (feature and test), `dbfe0404` (clippy: pass `Icon` by value). Head: `dbfe0404b0b4d3d248358582650d362b0340ea19`. Base: `b0731817`.

**Overlap with docket-1ph.16:** it works in `crates/docket-window/src/answered/`. I touched only `answered/withdrawn.rs` (not `answered.rs`), plus a test appended in `input_tests/answered.rs`. A textual conflict is possible in `withdrawn_row` if it edits the withdrawn row, and in the tests file if both append near the end.

## Tests
- Red before the change, green after: `input_tests::answered::narrow_withdrawn_row_stacks_title_over_facts`. Red message: `the title gets the row width, not 7px`. It checks a 1198 px window with the panel under 500 px: the title is wider than 150 px and one 22 px line, the row is 60 px tall, the chevron sits within the title line, and ticket, pill and date sit below the title and inside the row.
- Wide layout unchanged, covered by the existing `withdrawn_ledger_renders_compact_expanded_and_filtered_in_both_sizes_and_themes` and `withdrawn_ledger_wraps_only_a_long_title` (both still green). The 658 px capture is also identical to main (0 px differing).

## Evidence
Captured: b0731817059d58c9b8c74145e63ee9b9914a483e dbfe0404b0b4d3d248358582650d362b0340ea19

Before is a build of `main` at the brief's base `b0731817` (main has since moved to `f0b9d14a`; the withdrawn row code was not changed by it). After is this head. Setup: a private headless Sway (`WLR_BACKENDS=headless`), the real `docket ui` window in a fixture home (made-up repo `ferry-*`, made-up questions), `launcher.json` seeded only in the fixture home, real pointer input through a wlr virtual pointer, split set with `docket ui send split 75`. Light uses a made-up Latte-style `colors.toml` in the fixture state dir. Crops are the review-desk panel (292×555 at 1198, 648×555 at 658).

Manifest: `~/dev/utils/docket/builds/docket-xg4.49/evidence/manifest.json` (absolute paths, `before-NAME.png` / `after-NAME.png` in the same folder).

| change | what shows |
|---|---|
| narrow-long-1198-dark | before: title is one or two letters per line (7 px wide); after: title cut with an ellipsis, facts on line two |
| narrow-short-1198-dark | after: same two-line shape for "Keep the Dec ferry?" |
| narrow-long-1198-light | same as long dark, light theme |
| narrow-expanded-1198-dark | after: chevron points down, the detail opens under the two-line row, unchanged |
| wide-658-light | before and after identical (0 px differing) |

Not pictured as in the design round: the withdrawn row is last in the list here (the real window sorts answered rows first), not between answered rows. Dates read "Withdrawn Dec 23" (fixture date), not Dec 17.

## Final gate
`cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.49 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`

Result: `gates fix/docket-xg4.49-withdrawn-narrow: ok` at `dbfe0404` (fmt, clippy, test 569 s, deny, lint-floor, guard-text, script-tests, mac-tests all passed; recorded in `builds/docket-xg4.49/gates.json`). The first gate run failed on clippy (`trivially_copy_pass_by_ref` on `chevron`); fixed in `dbfe0404` and re-run. Listed gate command recorded at this head: that same one command (`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`). Gate terminals: `t7s8` (failed run, ended) and `t7sc` (passed, ended).

## Review notes
- **Standards:** one guard (`narrow`) selects the layout; the title and facts cells and their `hit!` names are unchanged; the chevron moved into a small helper used by both layouts. No new abstraction beyond that. fmt and clippy clean.
- **Spec:** matches the pick: two lines under 500 px, 60 px row, same shape for short titles, wide layout and expanded detail unchanged. Pictured check on the real window.
- **Risk:** no persistence, wire format or public API touched. The narrow test measures geometry, not pixels; the pictures cover the look.
- **Unverified:** light theme uses a made-up palette, not an Omarchy theme. The prior design round's own pictures were not available to diff against, so "same as pictured" is my reading of the report, not a pixel comparison.
- **Harness notes:** `docket ui shot` refuses to overwrite a file. A virtual pointer is needed for clicks in headless Sway (a small C client under my scratchpad). Scratch Sway and app processes were stopped by PID; no `hc` children other than the two gate terminals.
- **Discovered work:** none.

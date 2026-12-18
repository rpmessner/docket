# Report: docket-xg4.7 (Design round — mockups only)

## What changed
- Built a throwaway Backlog button layout mockup prototype and offscreen `Request::Shot` capture harness on branch `design/docket-xg4.7` (`9c1632cc7c05c8b715a5750b1eedf83831e41917`), gated strictly behind `#[cfg(test)]` with `Mockup::Current` as default so non-test builds and existing tests remain unchanged.
  - Modified `crates/docket-window/src/backlog.rs` and `crates/docket-window/src/input_tests.rs`.
  - Added `crates/docket-window/src/input_tests/backlog_design.rs`.
- Wrote `~/dev/utils/docket/builds/docket-xg4.7/design-pack.md` covering skip tests (`Data`, `State`, `Flows`), full Backlog row scope (standalone, epic child, New not decided, Confirming, Locked), `ui-patterns` states, `ux-critique` findings on all 16 rendered captures, and `ux-laws` rationale.
- Captured 16 whole-window `Request::Shot` PNGs with made-up `harbour` and `lantern` repos in `~/dev/utils/docket-backlogbtns/.pi/design/docket-xg4.7/`.
- Published all 16 images via coordinator (`pr-assets` commit `cdc6eebf363eda8e5769ff3b21c1ebfb27f00c7a`). No product code kept from this round; no `Try it` preview.

## Options and recommendation

### Option → change mapping
- **Local capture folder:** `~/dev/utils/docket-backlogbtns/.pi/design/docket-xg4.7/`
- **Changes (4 views per option — All projects → Backlog showing both standalone rows `harbour-12` / `lantern-4` and epic-child rows `harbour-1.4` / `lantern-2.1`):**
  - `1198-dark` — Split window (`1198×780`), dark theme.
  - `1198-light` — Split window (`1198×780`), light theme.
  - `658-dark` — Narrow single-pane window (`658×780`), dark theme.
  - `658-light` — Narrow single-pane window (`658×780`), light theme.
- **Options (4 files per change):**
  - `current` — Baseline today: standalone rows put outlined `Approve` + `Close as stale` side-by-side at equal weight; epic-child rows stack `Use epic approval` (filled), `Approve` (outlined), and `Close as stale` (outlined) in a centered three-width pyramid.
  - `right-column` (Option A) — Uniform `156px` top-aligned right action column (`gap: 6px`) with full-width `32px` buttons on every row: top approval in `kit::primary` (`t.accent` fill), alternate `Approve` on epic children in `kit::secondary` (`t.foreground` ink), and `Close as stale` in `kit::secondary` (`t.muted` ink at rest, `t.colors[2]` destructive wash/border on hover).
  - `right-quiet-close` (Option B — **Recommended**) — Same `156px` top-aligned right action column, keeping constructive approvals as full-width `32px` buttons (`kit::primary` then optional `kit::secondary`) and demoting `Close as stale` to a `26px`-tall centered underlined link (`kit::Kind::Link`, `t.muted` ink at rest, `t.colors[2]` destructive wash on hover) with extra vertical separation (`8px` gap).
  - `bottom-bar` (Option C) — Single-column row with full-width ticket detail above one split horizontal action bar (`justify_between`): constructive approvals (`kit::primary`, optional `kit::secondary`) grouped on the left at natural width, `Close as stale` (`kit::secondary`, `t.muted` ink) pushed to the far right edge.

### Recommendation
**Option B (`right-quiet-close`)** is recommended, with **Option A (`right-column`)** as the clean fallback if you prefer every Backlog action to stay a full `32px` bordered button (`kit::primary` + `kit::secondary` only):
- **Three clear visual tiers (Von Restorff Effect, Law of Similarity):** On 3-action rows, `Use epic approval` (filled primary) > `Approve` (outlined secondary) > `Close as stale` (underlined quiet link) removes the stacked-boxes clutter of `right-column` while keeping the primary approval unmistakable on both 2-action and 3-action rows.
- **One steady right rail & vertical density (Law of Continuity, Law of Proximity, Fitts's Law):** Every row places its primary approval at the exact top-right `156px` slot, separates destructive `Close as stale` by extra whitespace while keeping a generous `156×26px` pointer hit area (`kit`'s compact height token), and fits all 4 rows cleanly above the fold at both `658` and `1198`.
- **Tradeoff with `bottom-bar` (Option C):** `bottom-bar` gives ticket titles 100% width and puts the widest horizontal gap between approve and `Close as stale`, but adds ~`40px` height to every 2-button row — clipping `lantern-2.1` off the bottom of the `780px` viewport at both `658` and `1198` — and interleaves blue buttons into the left text-scanning column.

## Evidence (pinned `pr-assets` URLs)
Image: https://github.com/rpmessner/docket/blob/cdc6eebf363eda8e5769ff3b21c1ebfb27f00c7a/docket-xg4.7/1198-dark/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/cdc6eebf363eda8e5769ff3b21c1ebfb27f00c7a/docket-xg4.7/1198-dark/right-column.png?raw=true
Image: https://github.com/rpmessner/docket/blob/cdc6eebf363eda8e5769ff3b21c1ebfb27f00c7a/docket-xg4.7/1198-dark/right-quiet-close.png?raw=true
Image: https://github.com/rpmessner/docket/blob/cdc6eebf363eda8e5769ff3b21c1ebfb27f00c7a/docket-xg4.7/1198-dark/bottom-bar.png?raw=true
Image: https://github.com/rpmessner/docket/blob/cdc6eebf363eda8e5769ff3b21c1ebfb27f00c7a/docket-xg4.7/1198-light/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/cdc6eebf363eda8e5769ff3b21c1ebfb27f00c7a/docket-xg4.7/1198-light/right-column.png?raw=true
Image: https://github.com/rpmessner/docket/blob/cdc6eebf363eda8e5769ff3b21c1ebfb27f00c7a/docket-xg4.7/1198-light/right-quiet-close.png?raw=true
Image: https://github.com/rpmessner/docket/blob/cdc6eebf363eda8e5769ff3b21c1ebfb27f00c7a/docket-xg4.7/1198-light/bottom-bar.png?raw=true
Image: https://github.com/rpmessner/docket/blob/cdc6eebf363eda8e5769ff3b21c1ebfb27f00c7a/docket-xg4.7/658-dark/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/cdc6eebf363eda8e5769ff3b21c1ebfb27f00c7a/docket-xg4.7/658-dark/right-column.png?raw=true
Image: https://github.com/rpmessner/docket/blob/cdc6eebf363eda8e5769ff3b21c1ebfb27f00c7a/docket-xg4.7/658-dark/right-quiet-close.png?raw=true
Image: https://github.com/rpmessner/docket/blob/cdc6eebf363eda8e5769ff3b21c1ebfb27f00c7a/docket-xg4.7/658-dark/bottom-bar.png?raw=true
Image: https://github.com/rpmessner/docket/blob/cdc6eebf363eda8e5769ff3b21c1ebfb27f00c7a/docket-xg4.7/658-light/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/cdc6eebf363eda8e5769ff3b21c1ebfb27f00c7a/docket-xg4.7/658-light/right-column.png?raw=true
Image: https://github.com/rpmessner/docket/blob/cdc6eebf363eda8e5769ff3b21c1ebfb27f00c7a/docket-xg4.7/658-light/right-quiet-close.png?raw=true
Image: https://github.com/rpmessner/docket/blob/cdc6eebf363eda8e5769ff3b21c1ebfb27f00c7a/docket-xg4.7/658-light/bottom-bar.png?raw=true

## Review notes (diff `f6b8c4e641655e3f460219efac7112562e2883a9...9c1632cc`)
- **Standards:** Ready. Fixed initial `clippy::too_many_lines` (`backlog_row`), `clippy::let_underscore_untyped`, and `clippy::used_underscore_binding` before committing; zero `#[allow]` / `#[expect]`, zero `unsafe`, uses `docket_platform::save_capture` and `kit::control`. Declined to judge: `.unwrap()` in `backlog_design.rs` (explicitly permitted by `clippy.toml` `allow-unwrap-in-tests = true`).
- **Spec (`docket-xg4.7`, `docket-xg4`, Neon F10, `docs/specs/visual-system.md`):** Ready. Captures `current` plus 3 distinct options across 658/1198 and dark/light (16 PNGs total) with made-up `harbour`/`lantern` repos showing both standalone and epic-child rows in All projects → Backlog; aligns with `visual-system.md` button kinds and theme tokens; includes `design-pack.md`; no ticket status modified. Declined to judge: `"New, not decided"`, `"Confirming"`, and `"Locked"` Backlog rows are documented in `design-pack.md` for the build round rather than captured as extra PNGs to stay within the 16-picture cap.
- **Risk:** Ready. No persistence, wire format, public API, shared config, or concurrency changes. All mockup code is `#[cfg(test)]` and defaults to `Mockup::Current` (no-op); verified by `cargo clippy -p docket-window --all-targets --locked -- -D warnings` and `cargo test -p docket-window --locked backlog` (12 passed, 0 failed).

## Remaining work
- Owner picks an option from the 16 published pictures.
- Implementation round: apply the chosen layout and `kit` button hierarchy across all Backlog rows in `crates/docket-window/src/backlog.rs` (`kept_actions`, `Confirming`, `locked_button`) and `crates/docket-window/src/go/new.rs` (`new_actions` when `backlog == true`), and add window input tests verifying alignment/hierarchy across standalone and epic-child rows.

## Commit, sessions & gates
- **Branch / HEAD:** `design/docket-xg4.7` @ `9c1632cc7c05c8b715a5750b1eedf83831e41917` (base `f6b8c4e641655e3f460219efac7112562e2883a9`)
- **Scratch windows / child terminals:** None started.
- **Not verified:** Full workspace `scripts/gate.sh` (per brief: "No full gate in this round"; focused `docket-window` fmt, clippy, and backlog tests run and recorded instead).
- **Recorded gates (`flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock` → `closeout.py gate docket-xg4.7`):**
  1. `/usr/sbin/mise exec -- cargo fmt --all --check` (exit 0)
  2. `CARGO_BUILD_JOBS=4 nice -n 19 /usr/sbin/mise exec -- cargo clippy -p docket-window --all-targets --locked -- -D warnings` (exit 0)
  3. `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 /usr/sbin/mise exec -- cargo test -p docket-window --locked backlog` (exit 0, 12 passed, 0 failed)
  - Output: `check_gate docket-xg4.7: ok`, `gates design/docket-xg4.7: ok` at `9c1632cc7c05c8b715a5750b1eedf83831e41917`.

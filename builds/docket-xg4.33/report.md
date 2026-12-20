# docket-xg4.33: Board filter mockups

## Recommendation

**Show Done toggle.** The label names the column, and the check matches what the Board shows. `Blocked only` uses the same checked/unchecked treatment. **Open or All selector** makes both choices visible but takes a little more reading: `Open` and checked `Blocked only` mean “open work, narrowed to blocked.”

- **Done count:** Both mockups already show `Done (3)` when Done is hidden, including with Blocked only on. Keep it in both. It tells you what the filter hides; when Done is visible, the lane itself carries the count.
- **Underline:** The selector gives the chosen segment a short underline and heavier text as well as a tinted fill. The underline is a deliberate non-colour selection cue, not hover or link styling; the shared border keeps the two choices grouped.
- **Building mark:** The C-like mark is a frame of today's animated `Icon::Working`, not a new glyph. It is visible in the baseline too. `state_mark_colored` in `crates/docket-window/src/theme/widgets.rs` still applies `building_turn()`; neither mockup touches it.

## Pictures in evidence order

Local folder: `.pi/design/docket-xg4.33/`. Each pictured change maps to `show-done.png` for **Show Done toggle** and `open-or-all.png` for **Open or All selector**. The first change also has the sole shared `before.png`.

### Done shown · dark (`done-shown-dark`)
Image: https://github.com/rpmessner/docket/blob/1d692dffc378fb859db8970d4937af29d7131dde/docket-xg4.33/done-shown-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1d692dffc378fb859db8970d4937af29d7131dde/docket-xg4.33/done-shown-dark/show-done.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1d692dffc378fb859db8970d4937af29d7131dde/docket-xg4.33/done-shown-dark/open-or-all.png?raw=true

### Done hidden · dark (`done-hidden-dark`)
Image: https://github.com/rpmessner/docket/blob/1d692dffc378fb859db8970d4937af29d7131dde/docket-xg4.33/done-hidden-dark/show-done.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1d692dffc378fb859db8970d4937af29d7131dde/docket-xg4.33/done-hidden-dark/open-or-all.png?raw=true

### Blocked only · dark (`blocked-only-dark`)
Image: https://github.com/rpmessner/docket/blob/1d692dffc378fb859db8970d4937af29d7131dde/docket-xg4.33/blocked-only-dark/show-done.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1d692dffc378fb859db8970d4937af29d7131dde/docket-xg4.33/blocked-only-dark/open-or-all.png?raw=true

### Done shown · light (`done-shown-light`)
Image: https://github.com/rpmessner/docket/blob/1d692dffc378fb859db8970d4937af29d7131dde/docket-xg4.33/done-shown-light/show-done.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1d692dffc378fb859db8970d4937af29d7131dde/docket-xg4.33/done-shown-light/open-or-all.png?raw=true

### Done hidden · light (`done-hidden-light`)
Image: https://github.com/rpmessner/docket/blob/1d692dffc378fb859db8970d4937af29d7131dde/docket-xg4.33/done-hidden-light/show-done.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1d692dffc378fb859db8970d4937af29d7131dde/docket-xg4.33/done-hidden-light/open-or-all.png?raw=true

### Blocked only · light (`blocked-only-light`)
Image: https://github.com/rpmessner/docket/blob/1d692dffc378fb859db8970d4937af29d7131dde/docket-xg4.33/blocked-only-light/show-done.png?raw=true
Image: https://github.com/rpmessner/docket/blob/1d692dffc378fb859db8970d4937af29d7131dde/docket-xg4.33/blocked-only-light/open-or-all.png?raw=true

## UX critique

- **Affordance · minor tradeoff:** `All` needs the Board context to mean “including Done,” and `Open` with checked `Blocked only` takes two cues to read. The Show Done toggle is the clearer choice.
- **Hierarchy and density:** Selection stays secondary to the lanes. The hidden Done count stays next to the filters without adding another row.
- **Composition and typography:** The toggles reserve a checkmark slot so labels stay put. The selector groups both choices within one outline. Both options use the existing filter scale and fit at 1198 px.
- **Colour:** Selected ink against its fill measures 5.34:1 dark and 5.37:1 light. Neutral outlines against the control surfaces measure 3.02:1 and 3.22:1. The check or underline makes state visible without relying on blue.
- **Brand:** No separate brand guidance in the worktree. The mockups reuse the Board theme.

Full design pack: `builds/docket-xg4.33/evidence/design-pack.md`.

## Evidence and review

- **Source:** Local throwaway commit `9d06aa3ec5e47abfd76474194c21e008499fecd3` on `design/docket-xg4.33-hide-done`, against `793ad20291e89ba9098e58b966c2a83f140f1ef5`. No product branch changes or publication by this build. The coordinator published the images only.
- **Verified:** `nice -n 19 env CARGO_BUILD_JOBS=4 CARGO_INCREMENTAL=0 RUSTC_WRAPPER=/usr/sbin/sccache /usr/sbin/mise exec -- cargo build -p docket-cli --locked` passed. `python3 scripts/board-filter-prototype.py` captured 13 distinct 1198 × 560 PNGs in private headless Sway and checked the Board's event log for the real pointer activations. Render and OCR review confirmed three finished cards when shown, none when hidden, and only the two blocked cards with Blocked only on. All 13 GitHub blobs match the reviewed local files. No capture processes remain. Build job terminals `t37p` and `t37t` exited; no test sessions started.
- **Standards:** No Critical or Important findings. The throwaway harness uses isolated runtime and config paths; both mockups reuse theme tokens and the existing Board state machine. `git diff --check 793ad20291e89ba9098e58b966c2a83f140f1ef5...HEAD` and `command /usr/sbin/mise exec -- cargo fmt --all --check` passed at the committed HEAD. Worktree is clean.
- **Spec:** No Critical or Important findings. The before reproduces the active `Hide Done` label alongside the Done lane. Both alternatives cover the six requested comparisons without changing filtering rules, counts, or the Building icon.
- **Risk:** Not triggered: no persistence, wire, public API, shared config or product concurrency changes. The fixture's coordinator warning is expected in the sandbox.
- **Final gate:** The brief lists no product gate for this design-only round; no `closeout.py gate` commands were requested. Offline `docket check` in the main checkout returned `valid: true`, zero errors and five unrelated pre-existing warnings.
- **Remaining:** Owner pick, then a separate implementation. Narrow, hover, keyboard and screen-reader behavior were outside this picture round.

## Implementation comparison

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc bd4427f1d202c05ea1f19b529837b3cecf194e58

The six before/after pairs are under `evidence/compare/`. See [the implementation report](report-r2.md) for the results.

# Report: docket-u1l (Design round: mockups only)

## What changed
- Added a throwaway `#[cfg(test)]` mockup capture harness on `design/docket-u1l-answered-count` (`crates/docket-window/src/view/strip.rs`, `crates/docket-window/src/view.rs`, `crates/docket-window/src/input_tests.rs`, `crates/docket-window/src/input_tests/answered_mockup.rs`) to render whole-window `Request::Shot` captures with realistic made-up data (`Questions 1`, `Pull requests 2`, `Work approvals 0`, `Answered 109`, and `Backlog (2)` on the left pane).
- Wrote the design pack with `ui-patterns` states/copy and `ux-critique` findings at `~/dev/utils/docket/builds/docket-u1l/design-pack.md`.
- No product code is kept from this round (non-test builds are unchanged).

## Evidence
- Worktree capture folder: `~/dev/utils/docket-answeredcount/.pi/design/docket-u1l`
- Design pack: `~/dev/utils/docket/builds/docket-u1l/design-pack.md`
- Published `pr-assets` commit: `d4f03c5b3c012c6587074209b0dcdde45c79ed2c`
- Filed question: `docket-q-06c126b3f03b2a63`

### Option → change mapping
- **Today (`today` / `current.png`)**: Baseline. `Answered` shows `109` in the same orange `t.needs_you` attention pill (`t.dot`) as `Questions 1` and `Pull requests 2`.
- **Option A (`no-count` / `no-count.png`)**: Remove the count from the `Answered` tab (`Answered` only). Other tabs keep their orange attention pills unchanged.
- **Option B (`muted-count` / `muted-count.png`)**: Plain secondary parenthesized count `Answered (109)` in `t.muted` with `FontWeight::NORMAL` and no pill (hidden when 0), matching `Backlog (2)` on the left pane. Other tabs keep their orange attention pills unchanged.

No third option was added: a bare unparenthesized count (`Answered 109`) is a minor punctuation tweak rather than a genuinely different option, and a neutral pill still shares the pill silhouette of the attention badge.

### Pinned captures (12 images, evidence order)

Image: https://github.com/rpmessner/docket/blob/d4f03c5b3c012c6587074209b0dcdde45c79ed2c/docket-u1l/658-dark/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d4f03c5b3c012c6587074209b0dcdde45c79ed2c/docket-u1l/658-light/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d4f03c5b3c012c6587074209b0dcdde45c79ed2c/docket-u1l/1198-dark/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d4f03c5b3c012c6587074209b0dcdde45c79ed2c/docket-u1l/1198-light/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d4f03c5b3c012c6587074209b0dcdde45c79ed2c/docket-u1l/658-dark/no-count.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d4f03c5b3c012c6587074209b0dcdde45c79ed2c/docket-u1l/658-light/no-count.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d4f03c5b3c012c6587074209b0dcdde45c79ed2c/docket-u1l/1198-dark/no-count.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d4f03c5b3c012c6587074209b0dcdde45c79ed2c/docket-u1l/1198-light/no-count.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d4f03c5b3c012c6587074209b0dcdde45c79ed2c/docket-u1l/658-dark/muted-count.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d4f03c5b3c012c6587074209b0dcdde45c79ed2c/docket-u1l/658-light/muted-count.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d4f03c5b3c012c6587074209b0dcdde45c79ed2c/docket-u1l/1198-dark/muted-count.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d4f03c5b3c012c6587074209b0dcdde45c79ed2c/docket-u1l/1198-light/muted-count.png?raw=true

## Recommendation
Recommend **Option B (`muted-count`: `Answered (109)`)**:
- Reuses the exact non-urgent archive count grammar already established by `Backlog (2)` on the left pane (visible across the split divider at 1198px).
- Differentiates from attention pills by both shape (no pill) and color (`t.muted` vs `t.needs_you`), keeping WCAG AA contrast in both light and dark themes.
- Retains archive size as quiet context without creating false urgency.

If you prefer zero non-actionable numbers in the Decisions strip and ~38px more breathing room in the scrollable strip, pick **Option A (`no-count`)**.

## Review findings (against `b110f3eed3c292a56a6ce29b6a77c314c7b2a600`)
- **Standards**: No issues. Formatted with `cargo fmt --all`, zero compiler warnings, `#[cfg(test)]`-only prototype switch, no `#[allow]` or workspace lint changes.
- **Spec (`docket-u1l`)**: No issues. All 12 captures (today + 2 options × 2 widths × 2 themes) generated with `Request::Shot` and verified visually; exact counts (`Questions 1`, `Pull requests 2`, `Work approvals 0`, `Answered 109`) asserted in the test; other tabs keep their attention badges unchanged; design pack includes skip tests, `ui-patterns` states/copy, and all visual `ux-critique` lenses.
- **Risk**: No issues. No persistence, wire format, public API, shared config, or concurrency changes; thread-local test style resets to `Today` at test end. No scratch windows or child terminals were started.

## Remaining work
- Owner picks between Option A (`no-count`) and Option B (`muted-count`) on `docket-q-06c126b3f03b2a63`.
- Implementation round applies the chosen option to `crates/docket-window/src/view/strip.rs` (and updates `answered_tab_shows_a_count_pill` in `crates/docket-window/src/input_tests/answered.rs`) on a clean branch and runs the full Rust gate.

## Commit
- `72c9cdbf8d30652caf240c6641ae23a0d22ac938` on `design/docket-u1l-answered-count` (`design(docket-u1l): add throwaway mockup capture harness for Answered tab count`)

## Final gate
No full gate in this mockup-only round. Recorded focused gates at `72c9cdbf8d30652caf240c6641ae23a0d22ac938` via `closeout.py gate`:
- `/usr/sbin/mise exec -- cargo fmt --all --check` — pass
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 /usr/sbin/mise exec -- cargo test -p docket-window --locked input_tests::answered` — pass (`7 passed; 0 failed`)
- `closeout.py gate` output:
  - `check_gate docket-u1l: ok`
  - `gates design/docket-u1l-answered-count: ok`

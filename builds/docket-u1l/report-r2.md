# Report: docket-u1l · Answered tab muted count

Captured: 7c5c9450d97f17372f8ccf8cbabefc59e30115af 26a75866c782add9e43d2430a6038f8e68b778ee

## What changed
- `crates/docket-window/src/view/strip.rs` (`Item::button`): rendered the `Answered` tab's count (`event: None`) as plain secondary text `({count})` in `t.muted` with `FontWeight::NORMAL` and no attention pill (hidden when `0`), matching `Backlog (2)` on the left pane and the owner's approved `Muted count` design (`docket-q-06c126b3f03b2a63`). Every pending tab (`Inbox`, `Questions`, `Your steps`, `Pull requests`, `Work approvals`) continues through `panes::decision_tab` with its attention badge unchanged. Added the test-only `crate::hit!("{} count {}")` marker for direct bounds/ink assertions.
- `crates/docket-window/src/input_tests/colours.rs`: added `assert_no_ink` and `assert_frame_no_ink` (sharing a `frame_has_ink` helper with `assert_frame_ink`) to assert the absence of a colour role inside an element's painted bounds.
- `crates/docket-window/src/input_tests/answered.rs`: replaced `answered_tab_shows_a_count_pill` with `answered_tab_shows_a_muted_count_without_attention_badge` (TDD: failed red before the `strip.rs` change, passed green after), verifying in both Dark and Light appearances that 0 answered shows no count, `Questions`/`Pull requests`/`Work approvals` keep their `t.wash(t.needs_you, 15)` attention pills, and `Answered` draws `Answered count 1` in `t.muted` without attention pill ink in both inactive and active states. Added `answered_tab_count_captures` gated on `DOCKET_ANSWERED_COUNT_SHOTS` using the made-up `harbour` fixture (`Questions 1`, `Pull requests 2`, `Work approvals 0`, `Answered 109`, `Backlog (2)`).

## Evidence
- Capture folder (in main checkout `~/dev/utils/docket/builds/docket-u1l/evidence/`):
  - Before (`2747bdf2ef757d830c0b09b307c295a5347b7af2`, identical to `7c5c9450d97f17372f8ccf8cbabefc59e30115af` for the unlinked `harbour` fixture):
    - `~/dev/utils/docket/builds/docket-u1l/evidence/before-658-dark.png`
    - `~/dev/utils/docket/builds/docket-u1l/evidence/before-658-light.png`
    - `~/dev/utils/docket/builds/docket-u1l/evidence/before-1198-dark.png`
    - `~/dev/utils/docket/builds/docket-u1l/evidence/before-1198-light.png`
  - After (`26a75866c782add9e43d2430a6038f8e68b778ee`):
    - `~/dev/utils/docket/builds/docket-u1l/evidence/after-658-dark.png`
    - `~/dev/utils/docket/builds/docket-u1l/evidence/after-658-light.png`
    - `~/dev/utils/docket/builds/docket-u1l/evidence/after-1198-dark.png`
    - `~/dev/utils/docket/builds/docket-u1l/evidence/after-1198-light.png`
- Visual inspection of all 8 whole-window `Request::Shot` captures confirms `Answered (109)` renders as plain muted text matching `Backlog (2)` at 658 and 1198 in both dark and light themes, with no clipping and all other tabs keeping their rose attention pills.
- Focused TDD run: `answered_tab_shows_a_muted_count_without_attention_badge` failed before the `strip.rs` edit (`missing Answered count 1`) and all 7 `input_tests::answered` tests passed after.

## Review notes
Reviewed diff against `2747bdf2ef757d830c0b09b307c295a5347b7af2` (and post-merge against `7c5c9450d97f17372f8ccf8cbabefc59e30115af`) in-session. No open Critical or Important findings.
- **Standards**: Fixed a `clippy::too_many_lines` warning in `answered_tab_count_captures` by extracting `seed_harbour_repo` and `seed_harbour_questions`. Formatted with `cargo fmt`, zero compiler/clippy warnings, `scripts/guard-text.sh` clean with 0 expectations.
- **Spec (`docket-u1l`, `docket-q-06c126b3f03b2a63` Muted count)**: Matches the approved `Muted count` design (`(N)` in `t.muted`, `FontWeight::NORMAL`, no pill, hidden at 0, other tabs unchanged). `tab_range` measures `Item::button`, so tab widths and strip scrolling automatically stay in sync.
- **Risk**: Presentation-only change in `docket-window` plus test helpers. No persistence, wire format, public API, shared config, or concurrency changes. No scratch windows or child terminals started.

## Remaining work
None.

## Commits
- `9570f090f2e7cd1a77fd5283fc1416bb03b0193c` — `fix(docket-u1l): render Answered tab count as plain muted text`
- `26a75866c782add9e43d2430a6038f8e68b778ee` — `Merge commit '7c5c9450d97f17372f8ccf8cbabefc59e30115af' into fix/docket-u1l-answered-count`

## Final gate
Recorded at passing HEAD `26a75866c782add9e43d2430a6038f8e68b778ee` (base `7c5c9450d97f17372f8ccf8cbabefc59e30115af`) via:
```sh
(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-u1l --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh')
```
- Command list: `['nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh']`
- Exit code: `0`
- Output:
  - `check_gate docket-u1l: ok`
  - `gates fix/docket-u1l-answered-count: ok`

## Try it
Native GPUI window — no browser preview, service, URL, database, walkthrough JSON, or video. No child terminals or live windows started.

To reproduce the four `After` captures from `~/dev/utils/docket-answeredcount`:
```sh
out=$(mktemp -d)
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 DOCKET_ANSWERED_COUNT_SHOTS="$out" /usr/sbin/mise exec -- cargo test --locked -p docket-window --lib answered_tab_count_captures
printf '%s\n' "$out"/*.png
```
Open `after-1198-dark.png` or `after-1198-light.png`: `Answered (109)` on the right pane matches `Backlog (2)` on the left pane, while `Pull requests` and the left scroll chevron keep their rose attention pills.

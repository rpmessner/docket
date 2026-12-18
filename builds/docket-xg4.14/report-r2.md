# Report: docket-xg4.14

Design: docket-xg4.14 docket-q-05a05fac36f20bec 12dc67f7765ba3a4f7ab52805e3d37d9012891bf5c6e956185e3363b5ee8847e Header note

Visual change: docket-xg4.14/1198-dark: Move the pull-request button explanation under the waiting/Refresh header above the cards in wide dark view and unify on one uncontracted sentence.
Visual change: docket-xg4.14/1198-light: Move the pull-request button explanation under the waiting/Refresh header above the cards in wide light view and unify on one uncontracted sentence.
Visual change: docket-xg4.14/658-dark: Move the pull-request button explanation under the waiting/Refresh header above the cards in narrow dark view and unify on one uncontracted sentence.
Visual change: docket-xg4.14/658-light: Move the pull-request button explanation under the waiting/Refresh header above the cards in narrow light view and unify on one uncontracted sentence.

## What changed
- Moved the Pull requests action explanation in `crates/docket-window/src/pulls/view.rs` (`Shell::grouped_pull_cards`) from floating below the last on-target card to one constant `12px` muted line directly under the `'waiting'` / `Refresh` header, above the on-target cards:
  - `"Approve records your assent in docket; Send back asks the coordinator for a fix. Neither merges or changes the pull request."`
- Removed the state-dependent floating sentence below the cards (which previously switched between `"does not"` and `"doesn’t"` and omitted the `Approve` explanation whenever any PR had failures or conflicts).
- Kept the note hidden when the list is empty, loading, unavailable, or contains only off-target pull requests (`on_target.is_empty()`).
- Added real-rendering window input tests in `crates/docket-window/src/input_tests/pull_buttons/header_note.rs` (wired via `crates/docket-window/src/input_tests/pull_buttons.rs` and fixture helpers in `crates/docket-window/src/pulls/tests/buttons.rs`):
  - `header_note_sits_between_waiting_header_and_cards`: verifies at 1198/658 × dark/light that the header note is visible, sits strictly between `Refresh` and the first PR card (`#42`), has non-zero height, fits within window width, paints visible text ink inside its bounds, and leaves pure background pixels in the band below the last card (`#41`).
  - `header_note_is_constant_across_states_and_hidden_when_empty_or_loading`: verifies the note is hidden when empty or loading and stays constant above the cards for both ready and failing lists.
- Updated `crates/docket-window/src/input_tests/pane_pulls.rs` (`decision_places_survive_reload_and_hidden_panes`) to scroll the pull list to reveal `Approve` inside the 480px-tall test viewport after returning from the PR reader (matching `pane_pulls/screenshots.rs`), since the header note above the card shifts the single card down in a 480px viewport.

## Evidence
Captured: 20a275bb2f500a0759ac8e7eacf4417d186e349e 1399422bae36f031e49d6cb9998a8ef3c29203ea

- Evidence folder: `~/dev/utils/docket/builds/docket-xg4.14/evidence`
- Manifest: `~/dev/utils/docket/builds/docket-xg4.14/evidence/manifest.json`
  - `docket-xg4.14/1198-dark`: `1198-dark-before.png` (at `20a275bb`) → `1198-dark-after.png` (at `1399422b`)
  - `docket-xg4.14/1198-light`: `1198-light-before.png` (at `20a275bb`) → `1198-light-after.png` (at `1399422b`)
  - `docket-xg4.14/658-dark`: `658-dark-before.png` (at `20a275bb`) → `658-dark-after.png` (at `1399422b`)
  - `docket-xg4.14/658-light`: `658-light-before.png` (at `20a275bb`) → `658-light-after.png` (at `1399422b`)
- Capture method: headless GPUI whole-window `Request::Shot` at 1× scale with `capture_motion` set and restored, fictional `harbor` repo (`#42` Mergeable + `#41` Conflicts), 1198×920 and 658×920, Dark and Light themes. Inspected all 8 Before/After PNGs at full size: zero overlap, zero clipping, matches the owner's picked `Header note` pictures (`docket-q-05a05fac36f20bec`).
- TDD evidence:
  - **RED**: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib input_tests::pull_buttons::header_note` failed both tests (`header_note_sits_between_waiting_header_and_cards` at `1198-dark: header note should be visible`, `header_note_is_constant_across_states_and_hidden_when_empty_or_loading` at `assertion failed: s.visible(HEADER_HELP)`).
  - **GREEN**: After implementing `HEADER_HELP` in `pulls/view.rs`, `cargo test -p docket-window --locked --lib input_tests::pull_buttons` passed all 15 tests (and all 18 tests after merging `docket-v2x`).
  - **Gate regression fix**: First full gate caught `input_tests::pane_pulls::decision_places_survive_reload_and_hidden_panes` (`Verdict::Missing` at 520×480 because `Approve` sat below the 480px viewport bottom after adding the header note); scrolling `shell.scroll.pulls` after `Close` resolved it (`19 passed; 0 failed` in `input_tests::pane_pulls`, then full workspace gate green).
- No scratch windows or child terminals were started.

## Review findings
Diff reviewed against base `f6b8c4e641655e3f460219efac7112562e2883a9` (and verified after merges up to `20a275bb2f500a0759ac8e7eacf4417d186e349e`):

- **Standards**:
  - Fixed (Minor): Renamed `note_xs`/`note_ys` to `note_cols`/`note_rows` in `header_note.rs` to satisfy `clippy::similar_names`.
  - Fixed (Minor): Removed leftover `DOCKET_PR_NOTE_STAGE` skip branch and 4 narration comments from `crates/docket-window/src/input_tests/pull_buttons/header_note.rs` (`de1969bd`).
  - Open: None. No `#[allow]`, no `#[expect]`, no workspace lint relaxations, no `unwrap`/`expect`/`panic`/float arithmetic in production code.
  - Declined to judge: Card-level missing-evidence line at `crates/docket-window/src/pulls/view.rs` (`"Send back asks the coordinator for the missing evidence."`) — out of scope for `Header note` per `design-pack.md`.
- **Spec (`docket-xg4.14`, `docket-q-05a05fac36f20bec`, `visual-system.md`)**:
  - Open: None. Exact copy, `12px` size, `rgb(t.muted)` on `t.background` (>= 4.5:1 contrast in dark and light themes), placement under `'waiting'` / `Refresh` above cards, hidden when empty/loading/unavailable/off-target-only, and zero floating text below the last card.
  - Declined to judge: Expanded pull detail card (`pull_description`) — per `design-pack.md`, `Header note` applies to the list view only.
- **Risk**:
  - Open: None. No persistence, wire format, public API, shared config, or concurrency changes.
  - Confirmed and fixed during gate: Short-viewport (480px) pull list test `pane_pulls::decision_places_survive_reload_and_hidden_panes` needed `shell.scroll.pulls.scroll_to_bottom()` to reveal `Approve` (`d2b85404`).
  - Cleared: Card action geometry (`stationary_actions_and_guarded_approval`), off-target grouping (`off_target_pulls_grouped_and_refused`), and keyboard approval focus (`keyboard_approves_first_visual_card_across_refresh`) all pass. Safety fact: `HEADER_HELP` is a non-interactive `div` placed inside `Shell::grouped_pull_cards` only when `!on_target.is_empty()` inside the vertical flex column, proven by `input_tests::pull_buttons::header_note` and the full workspace suite.

## Remaining work
None. Ready for coordinator publication.

## Commits
On `feat/docket-xg4.14-pr-note` (HEAD `1399422bae36f031e49d6cb9998a8ef3c29203ea`, merged with integration tip `20a275bb2f500a0759ac8e7eacf4417d186e349e`):
- `6ca06c16` — `fix(docket-xg4.14): place pull request help note under waiting header`
- `de1969bd` — `test(docket-xg4.14): remove leftover stage toggle and narration comments`
- `7880d9eb` — `Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into feat/docket-xg4.14-pr-note`
- `d2b85404` — `test(docket-xg4.14): scroll Approve into 480px viewport after header note`
- `80a49a75` — `Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into feat/docket-xg4.14-pr-note`
- `61cf6360` — `Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into feat/docket-xg4.14-pr-note`
- `1399422b` — `Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into feat/docket-xg4.14-pr-note`

## Final gate
Recorded at passing HEAD `1399422bae36f031e49d6cb9998a8ef3c29203ea` (base `20a275bb2f500a0759ac8e7eacf4417d186e349e`):
- Command: `cd ~/dev/utils/docket && flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.14 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`
- Gate command recorded in `gates.json`: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` (exit `0`)
- Output:
  - `check_gate docket-xg4.14: ok`
  - `gates feat/docket-xg4.14-pr-note: ok`
- `docket check` in `~/dev/utils/docket`: `tickets valid`

## Try it
Browser checks: None (native GPUI desktop window; no devserve preview or walkthrough). Launch the built binary with `docket ui` from `~/dev/utils/docket-prnote` and open Decisions → Pull requests on a repository with open pull requests to see the header note directly below the `'waiting'` / `Refresh` row above the cards.

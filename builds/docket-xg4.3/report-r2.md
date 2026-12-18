# Report: docket-xg4.3 ("0 waiting" on Pull requests uses the attention colour)

Status: complete. Built with the owner's picked design **Pill above zero** (`docket-q-eeecbb80af497d37`, `c6a90f5b224217937865db6599af0f3ccc96e838e4c032db596921410f0174c8`).

## What changed
- `crates/docket-window/src/pulls/view.rs`:
  - Added shared helper `waiting_header(t: Theme, count: usize, detail: Option<String>, compact: bool) -> Div` used by both single-repo (`pull_cards`) and All-projects (`combined_pulls`) Pull requests headers.
  - At `count == 0`: renders calm muted `"Nothing waiting"` (dropping the zero digit and warm coral attention ink) followed by muted `"·"` and muted detail (`"read <age> ago"` on single-repo, `"Oldest first"` on All projects) in uniform `text_sm` (`text_xs` when `compact`, i.e. `< 400px`), fixing the previous mismatched `.text_sm().text_xs()` sizing.
  - At `count > 0`: renders the non-interactive visual-system tinted attention pill `t.pill(t.needs_you)` (`"{count} waiting"`, no hover/pointer/focus stop per `docs/specs/visual-system.md` Decisions 1, 3, and 4) followed by muted `"·"` and muted detail (`"read <age> ago"` / `"Oldest first"`).
  - Preserved `Stale · <reason>` error header, blank loading state before first fetch settles, and `"No open pull requests."` empty body unchanged.
- `crates/docket-window/src/pulls/tests.rs`:
  - Added test seeders (`seed_harbour_pulls`, `seed_empty_pulls`, `seed_stale_pulls`, `seed_repo_pull`) for deterministic headless Pull requests rendering tests.
- `crates/docket-window/src/input_tests.rs` & `crates/docket-window/src/input_tests/zero_waiting.rs`:
  - Registered `mod zero_waiting;` with 3 headless GPUI rendering tests exercising real `Request::Shot` pixels, font sizes, and layout geometry across single-repo (`1198`/`658`/`860` compact, Dark/Light, `0` and `1` waiting), empty & stale headers, and All projects (`Dark`/`Light`, `0`/`1`/`2` waiting).

## Evidence

Captured: 20a275bb2f500a0759ac8e7eacf4417d186e349e 8d31e2188dc19341c94a68a4f56484858476b0dc

### TDD (RED → GREEN)
- **RED** (against unmodified base `pulls/view.rs`):
  - Command: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib input_tests::zero_waiting`
  - Result: `0 passed; 3 failed` (`single_repo_pull_waiting_header_uses_muted_zero_and_pill_above_zero`, `single_repo_empty_and_stale_pull_headers`, `all_projects_pull_waiting_header_uses_muted_zero_and_pill_above_zero` all failed because unmodified code rendered coral `0 waiting` / bare `1 waiting` without the `Nothing waiting` muted zero, middot separator, or tinted pill).
- **GREEN** (with `waiting_header` implemented):
  - Command: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib input_tests::zero_waiting`
  - Result: `3 passed; 0 failed` (verifies exact rendered RGB ink for `t.muted`, `t.needs_you`, and `t.wash(t.needs_you, 15)`, absence of `t.needs_you` and pill wash at zero, matching font sizes, and left-to-right non-overlapping bounds against `Refresh`).
  - Adjacent window tests (`pulls::tests`, `input_tests::colours`, `input_tests::pull_buttons`, `input_tests::choose_project`): `43 passed; 0 failed`.

### Before / After captures
- Manifest: `~/dev/utils/docket/builds/docket-xg4.3/evidence/manifest.json`
- Folder: `~/dev/utils/docket/builds/docket-xg4.3/evidence/`
- Method: Real headless GPUI whole-window `Request::Shot` at `1×` scale, synthetic `harbour` repository (`#14`, `#15`, `read 12s ago`), `cache.error.is_none()` and `shell.pull_count` asserted before every shot. Before captured at integration tip `20a275bb2f500a0759ac8e7eacf4417d186e349e`, After captured at final HEAD `8d31e2188dc19341c94a68a4f56484858476b0dc`. Visually inspected all 10 PNGs: zero clipping, zero overlap, exact match to the approved `Pill above zero` design.
- Changes (5 pairs, distinct Before per change):
  - `docket-xg4.3/1198-dark`: `1198-dark-before.png` → `1198-dark-after.png` (Split dark, 0 waiting: coral `0 waiting read 12s ago` → muted `Nothing waiting · read 12s ago`)
  - `docket-xg4.3/1198-light`: `1198-light-before.png` → `1198-light-after.png` (Split light, 0 waiting)
  - `docket-xg4.3/658-dark`: `658-dark-before.png` → `658-dark-after.png` (Narrow Decisions dark, 0 waiting)
  - `docket-xg4.3/658-light`: `658-light-before.png` → `658-light-after.png` (Narrow Decisions light, 0 waiting)
  - `docket-xg4.3/1198-dark-one-waiting`: `1198-dark-one-waiting-before.png` → `1198-dark-one-waiting-after.png` (Split dark, 1 waiting: bare coral `1 waiting read 12s ago` → tinted `[1 waiting]` pill + muted `· read 12s ago`)

## Review findings (`code-review` against `6424850ba2a0b2bfa6d5fd8642c4fd55a492d6a7`)
- **Standards:**
  - *Fixed (Minor):* Reordered `waiting_header` parameters to place `t: Theme` first (`3c2ed118`), matching neighbouring helpers (`pull_color`, `pull_block`, `earlier_receipt`, `other_target_section`) in `crates/docket-window/src/pulls/view.rs`.
  - *Fixed (during implementation):* Refactored `check_waiting_header` in `zero_waiting.rs` to stay under clippy's `too_many_lines` and `too_many_arguments` limits without any `#[expect]`/`#[allow]` attributes (text guard baseline stays at 0 expectations).
  - *Open:* None.
  - *Declined to judge:* None.
  - *Verdict:* Ready.
- **Spec (`docket-xg4.3`, `docket-q-eeecbb80af497d37`, `design-pack.md`, `docs/specs/visual-system.md`):**
  - *Findings:* None. Both single-repo (`pull_cards`) and All-projects (`combined_pulls`) Pull requests headers implement **Pill above zero** verbatim, keep `Stale`, loading, and empty states intact, and follow visual system Decisions 1–4.
  - *Open:* None.
  - *Declined to judge:* Questions All-projects header (`crates/docket-window/src/questions/cards.rs:313`) — out of scope for `docket-xg4.3` (Pull requests only).
  - *Verdict:* Ready.
- **Risk:**
  - *What it does:* Purely presentational swap of waiting-count `Div` builders in `pull_cards` and `combined_pulls` plus `#[cfg(test)]` hit targets and tests. No persistence, wire format, public API, shared config, or concurrency changes.
  - *Safety fact (Level 4 proof):* `waiting_header` adds no interactive hitboxes or focus stops and `crate::hit!` compiles away in non-test builds; proven by headless GPUI pixel/layout tests (`zero_waiting` 3/3, adjacent pull/colour tests 43/43) and full workspace gate (`scripts/gate.sh` exit 0).
  - *Cleared:* Workspace-wide grep confirmed no existing tests assert on `"0 waiting"` or `"Oldest first"`; `Theme::pinned()` prevents macOS headless light-appearance drift; `Refresh` alignment and compact `< 400px` truncation verified.
  - *Open:* None.
  - *Verdict:* Ready.

## Remaining work
None.

## Commits
Branch `feat/docket-xg4.3-zero-pill` in `~/dev/utils/docket-zeropill`, passing HEAD `8d31e2188dc19341c94a68a4f56484858476b0dc`:
- `9c66d609` — `fix(docket-xg4.3): use muted zero and tinted pill above zero on Pull requests header`
- `3c2ed118` — `refactor(docket-xg4.3): place theme first in waiting_header`
- `38e207fc` — `chore(docket-xg4.3): merge feat/docket-dnc.37.3-split-desk into feat/docket-xg4.3-zero-pill` (`54adad05`)
- `8d31e218` — `chore(docket-xg4.3): merge feat/docket-dnc.37.3-split-desk (20a275bb) into feat/docket-xg4.3-zero-pill` (`20a275bb`)

## Final gate
- Command (run from `~/dev/utils/docket` under `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock`):
  `python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.3 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`
- Output:
  ```
  check_gate docket-xg4.3: ok
  gates feat/docket-xg4.3-zero-pill: ok
  ```
- Recorded in `~/dev/utils/docket/builds/docket-xg4.3/gates.json`:
  - `base`: `20a275bb2f500a0759ac8e7eacf4417d186e349e`
  - `tip`: `8d31e2188dc19341c94a68a4f56484858476b0dc`
  - `exit`: `0` (`2026-12-18T03:45:31.064640+00:00`)

## Try it
No browser preview (`Browser checks: None.`). No child terminals or scratch windows were started.

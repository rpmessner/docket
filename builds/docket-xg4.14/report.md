# Report: docket-xg4.14 (Design round: mockups only)

## What changed
- Added a throwaway `#[cfg(test)]` mockup capture harness on `design/docket-xg4.14` (`crates/docket-window/src/pulls/view.rs`, `crates/docket-window/src/pulls/view/actions.rs`, `crates/docket-window/src/pulls.rs`, `crates/docket-window/src/pulls/tests/buttons.rs`, `crates/docket-window/src/input_tests.rs`, `crates/docket-window/src/input_tests/pull_help_mockup.rs`) to render whole-window `Request::Shot` captures of the Pull requests screen with realistic made-up `harbor` data (`#42` Mergeable + `#41` Conflicts).
- Wrote the design pack with skip tests, `ui-patterns` states/copy, and visual `ux-critique` findings at `~/dev/utils/docket/builds/docket-xg4.14/design-pack.md`.
- No product code is kept from this round (non-test builds are unchanged).

## Evidence
- Worktree capture folder: `~/dev/utils/docket-prhelp/.pi/design/docket-xg4.14`
- Design pack: `~/dev/utils/docket/builds/docket-xg4.14/design-pack.md`
- Published `pr-assets` commit: `9ed8595bbf15c6fceded862b47eb5eb952a8ce8c` (all 16 published blobs verified byte-for-byte against the local PNGs via SHA-256)
- Filed question: `docket-q-05a05fac36f20bec`
- Capture details: real headless GPUI whole-window `Request::Shot` with `capture_motion` set and restored, 1× scale, 658×920 and 1198×920, dark and light themes. Inspected all 16 PNGs at full size: zero overlap, zero clipping.

### Option → change mapping
- **Today (`current.png`)**: Baseline. One state-dependent sentence floats detached in empty pane background beneath `#41` (`"Send back asks the coordinator for a fix. It doesn’t change the pull request or revoke approval."`), uses `"doesn’t"` (the lone contraction in `docket-window` UI copy, contrasting with `"does not"` elsewhere), and hides the `Approve` explanation for `#42` because `#41` has conflicts.
- **Option A — Per-card footer (`inside-card.png`)**: Removes the floating sentence below the list. Adds a `1px` `t.border` hairline and muted `11.5px` help line inside each PR card directly below `pull_actions`, matching that card's state and unified on `"does not"`:
  - Approve-side cards (`#42`): `"Approve records your assent in docket. It does not merge or submit a review."`
  - Send-back-side cards (`#41`): `"Send back asks the coordinator for a fix. It does not change the pull request or revoke approval."`
- **Option B — Header note (`header-note.png`)**: Removes the floating sentence below the list. Anchors one constant `12px` muted line directly under the `Pull requests` status/Refresh bar above the first card:
  - `"Approve records your assent in docket; Send back asks the coordinator for a fix. Neither merges or changes the pull request."`
- **Option C — Button tooltips (`tooltips.png`)**: Removes the floating sentence below the list. Attaches the action-specific explanation as a standard `crate::connection::Tip` hover tooltip on `Approve on Local` and `Send back` (unified on `"does not"`). Because `Request::Shot` is pointerless, the mockup renders the anchored `Approve on Local` tooltip on `#42`; in live use it appears only on hover.

### Pinned captures (16 images, evidence order)

Image: https://github.com/rpmessner/docket/blob/9ed8595bbf15c6fceded862b47eb5eb952a8ce8c/docket-xg4.14/658-dark/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9ed8595bbf15c6fceded862b47eb5eb952a8ce8c/docket-xg4.14/658-light/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9ed8595bbf15c6fceded862b47eb5eb952a8ce8c/docket-xg4.14/1198-dark/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9ed8595bbf15c6fceded862b47eb5eb952a8ce8c/docket-xg4.14/1198-light/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9ed8595bbf15c6fceded862b47eb5eb952a8ce8c/docket-xg4.14/658-dark/inside-card.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9ed8595bbf15c6fceded862b47eb5eb952a8ce8c/docket-xg4.14/658-light/inside-card.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9ed8595bbf15c6fceded862b47eb5eb952a8ce8c/docket-xg4.14/1198-dark/inside-card.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9ed8595bbf15c6fceded862b47eb5eb952a8ce8c/docket-xg4.14/1198-light/inside-card.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9ed8595bbf15c6fceded862b47eb5eb952a8ce8c/docket-xg4.14/658-dark/header-note.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9ed8595bbf15c6fceded862b47eb5eb952a8ce8c/docket-xg4.14/658-light/header-note.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9ed8595bbf15c6fceded862b47eb5eb952a8ce8c/docket-xg4.14/1198-dark/header-note.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9ed8595bbf15c6fceded862b47eb5eb952a8ce8c/docket-xg4.14/1198-light/header-note.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9ed8595bbf15c6fceded862b47eb5eb952a8ce8c/docket-xg4.14/658-dark/tooltips.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9ed8595bbf15c6fceded862b47eb5eb952a8ce8c/docket-xg4.14/658-light/tooltips.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9ed8595bbf15c6fceded862b47eb5eb952a8ce8c/docket-xg4.14/1198-dark/tooltips.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9ed8595bbf15c6fceded862b47eb5eb952a8ce8c/docket-xg4.14/1198-light/tooltips.png?raw=true

## Recommendation
Recommend **Option A (`inside-card`)**:
- Strongest Gestalt Proximity: each help sentence sits directly beneath the card's own action buttons inside the card surface, so it literally sits with what it explains.
- Solves mixed-state lists cleanly (`#42` explains `Approve`, `#41` explains `Send back`) and carries automatically into the expanded pull detail view (`pull_description`).
- Keeps the safety reassurance ("It does not merge or submit a review") visible at a glance without requiring hover, and unifies on docket's house uncontracted `"does not"` style.

Alternatives:
- Pick **Option B (`header-note`)** if you want the explanation always visible without adding ~32 px of height or repeating text across multi-card lists.
- Pick **Option C (`tooltips`)** if you prefer zero persistent help text in the pane and want the explanations strictly on hover over `Approve on Local` and `Send back`.

## Review findings (against `399c833989b6ebd297c1913593ae1a082d5ae515`)
- **Standards**: No issues. `cargo fmt --all --check` and `git diff --check` pass; `cargo check -p docket-window --locked` compiles with zero warnings; all prototype toggles are gated under `#[cfg(test)]`; no `#[allow]` or workspace lint changes.
- **Spec (`docket-xg4.14`)**: No issues. All 16 whole-window `Request::Shot` captures (Today + 3 options × 2 widths × 2 themes, within the 16-picture cap) rendered with realistic made-up `harbor` data and inspected visually with zero overlap or clipping; wording unified on `"does not"` across all options; design pack includes skip tests, `ui-patterns` states/copy, and all active `ux-critique` lenses.
- **Risk**: No issues. No persistence, wire format, public API, shared config, or concurrency changes; thread-local `HELP_STYLE` resets to `HelpStyle::Today` at the end of `pull_help_mockup_captures`. No scratch windows or child terminals were started.

## Remaining work
- Owner picks between Option A (`inside-card`), Option B (`header-note`), and Option C (`tooltips`) on `docket-q-05a05fac36f20bec`.
- Implementation round applies the chosen option on a clean branch (unifying the `MissingEvidence` line in `crates/docket-window/src/pulls/view.rs:841` if `inside-card` is picked), adds regression tests, and runs the full Rust gate.

## Commit
- `0608cb194aff38465c154b31ba4e54e88f06e5eb` on `design/docket-xg4.14` (`design(docket-xg4.14): add throwaway mockup capture harness for PR help text`)

## Final gate
No full gate in this mockup-only round. Recorded focused gates at passing HEAD `0608cb194aff38465c154b31ba4e54e88f06e5eb` via `closeout.py gate`:
- `/usr/sbin/mise exec -- cargo fmt --all --check` — pass
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib input_tests::pull_help_mockup` — pass (`1 passed; 0 failed`)
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib input_tests::pull_buttons` — pass (`13 passed; 0 failed`)
- `closeout.py gate` output:
  - `check_gate docket-xg4.14: ok`
  - `gates design/docket-xg4.14: ok`

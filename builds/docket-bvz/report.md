# docket-bvz report

Worktree: ~/dev/utils/composerkeys, branch feat/docket-bvz-composer-keys, HEAD c8875f55.

## What changed

In the Results tab's review comment composer:

- Esc, while the composer's editor has focus, cancels the comment unsaved (same path as Cancel).
- Ctrl-Enter saves exactly as Save comment does.
- Plain Enter still inserts a line.
- The window's root Esc handler (Close) steps aside while the composer editor has focus, so Esc does not also close the ticket.

Files:
- `crates/docket-window/src/results.rs`: `composer_focused`, `composer_key`.
- `crates/docket-window/src/results/view.rs`: capture-phase key listener on the composer box. Capture is needed because the editor's own key handler turns Enter into a newline before a bubble listener would see Ctrl-Enter.
- `crates/docket-window/src/view.rs`: root Esc guard.
- `crates/docket-window/src/input_tests/results.rs`: three seam tests (Esc cancels, Ctrl-Enter saves, plain Enter adds a line).

No look change; nothing outside the composer's keys changed.

## Commits

- `a9c5ef03` feat(docket-bvz): review composer Esc cancels, Ctrl-Enter saves
- `c8875f55` merge of `origin/feat/docket-dnc.37.3-split-desk` (9a0b3a3a) into the branch, per the Done-when merge step. The tip had moved past base 5773459.

Nothing pushed.

## Evidence (red then green)

- Before the change: `review_comment_escape_cancels_unsaved` and `review_comment_ctrl_enter_saves_like_save` failed (Esc closed the composer's ticket view; Ctrl-Enter inserted a newline). `review_comment_plain_enter_still_adds_a_line` passed.
- After: the three `review_comment` tests pass.
- `cargo fmt --all --check`: ok.
- `cargo clippy --workspace --all-targets --all-features --locked` with `CARGO_BUILD_WARNINGS=deny`: ok, rc 0.
- `cargo test -p docket-window --locked`: 868 passed, 0 failed.
- `cargo test --workspace --locked` (CARGO_BUILD_JOBS=3, RUST_TEST_THREADS=3): rc 0, all suites ok.
- `python3 scripts/lint_floor.py guard/lints.floor.toml Cargo.toml`: lint floor ok (68 entries).
- `scripts/guard-text.sh`: ok (1604 tests, 0 expectations).
- `python3 -m unittest discover -s scripts -p 'test_*.py'`: 61 tests OK.
- `cargo deny --locked check`: advisories, bans, licenses, sources ok.

## Final gate: passed through closeout at c8875f55

Run as the coordinator directed, from the main checkout root:

```
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-bvz --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Result: `check_gate docket-bvz: ok`, `gates feat/docket-bvz-composer-keys: ok`, exit 0. Recorded in `builds/docket-bvz/gates.json` (base 9a0b3a3a, tip c8875f55). The earlier attempt was refused for running from the worktree, not from a failure.

The per-component checks listed above were also run in the worktree before the gate.

## Review notes

- Standards: follows the backlog editor's root guard pattern and the existing capture-listener style. No new dependencies. rustfmt clean.
- Spec (docket-bvz How to check): Esc closes the composer unsaved and keeps the review open; Ctrl-Enter saves; keys do not clash (Ctrl-Enter is not bound in the platform shortcut table; Esc only steps aside while the composer editor has focus).
- Risk: persistence goes through the existing `save_comment` / `write_drafts` path; no wire formats, public APIs, or shared config touched; no concurrency change.
- Findings fixed: none needed.
- Open, not changed:
  - Esc with focus outside the composer editor (e.g. after Tab to another control) still closes the ticket, as before.
  - Ctrl-Enter is only Ctrl; Cmd-Enter on macOS is not handled, as the brief specified Ctrl-Enter.

## Try it

Not run. The brief sets Browser checks to None and Visual change to No, so no preview or walkthrough was started. The key behaviour is verified at the window test seam only, not in a live window.

## Remaining work

1. None for this build. Coordinator keeps merge commit `c8875f55` per instruction.

## Test sessions

None started. No `hc kill` needed.

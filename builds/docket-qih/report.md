# docket-qih report

## What changed

A design picture on a pr-assets pull card that only the owner or coordinator can't fix now makes the card `MissingEvidence`: Approve stays disabled and Send back is enabled. Pictures still loading or retrying stay `Checking` with no Send back.

- `crates/docket-window/src/pulls/decision.rs`: the blocker check that made `MissingEvidence` was local-only (`is_local() && Missing|Replace`). It now applies to any source and counts `Missing | Replace | Retry`. `Retry` is the pr-assets download-failure state. `Trying`, `Checking` and `Setup` still wait in `Checking`. The `is_local()` check was dropped because `Retry` never occurs locally and `Missing` never occurs on pr-assets, so local behaviour is unchanged.
- `crates/docket-window/src/pulls/design.rs`: test-only `Evidence::outside_fixture`.
- `crates/docket-window/src/pulls/tests/buttons.rs`: `"outside"` fixture state, `first_key` helper.
- `crates/docket-window/src/input_tests/pull_buttons.rs`: new tests `owner_unfixable_picture_offers_send_back` and `picture_still_loading_has_no_send_back`. `"outside"` added to the stationary geometry list.
- `crates/docket-window/src/input_tests/wake/marked_pull.rs`: `picture_reasons` assertion flipped. The `retry` (download failure) and `size` (`Too large`, `The coordinator must replace it`) cases now show Send back. This is the one assertion that encoded the old behaviour.

No `docket-core` change, no wire format, persistence, or public API change.

## Commits

- `141f527a` Offer Send back for design pictures the owner cannot fix
- `6fd2fdc4` Merge remote-tracking branch `origin/feat/docket-dnc.37.3-split-desk` (merged at the coordinator's request; clean merge)
- `065cf401` Format owner-unfixable picture test (rustfmt fix after the first gate failed on the new test)

Not pushed. No PR opened.

## Evidence

- TDD: with the picture blocker disabled, `owner_cannot_fix_a_picture_failure_so_send_back_is_offered` and `owner_unfixable_picture_offers_send_back` failed. With the change, all pass. `picture_still_loading_has_no_send_back` passes both ways (it guards the Loading case).
- `cargo test -p docket-window --lib`: 816 passed, 0 failed (before the merge; the merge touched only tickets and builds docs, see gate below).
- `cargo fmt --all --check`: ok after `065cf401`.
- Final gate: `closeout.py gate docket-qih --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` run under the shared lock from the main checkout. Output: `check_gate docket-qih: ok`, `gates fix/docket-qih-send-back: ok`, `EXIT 0`. Log: `/tmp/qih-gate.log`.
- Gate recorded at HEAD `065cf401`, command list: the single gate command above.

## Review notes

- Standards: the decision uses the existing `decision::machine!` table (`MissingEvidence` → `SendBack`, refusals for `Approve`). The picture-state check is a `matches!` in `decision()`, which is the same place the old local-only check lived. No new state machine. Comment explains which picture states block.
- Spec: Approve disabled and Send back enabled for an Outside-viewer picture; Send back writes a record (`sent_back::read` returns `Some`); loading picture keeps "Loading…" with no Send back. All met.
- Risk: no persistence, wire, API or concurrency change. Local-source behaviour preserved (see above).
- Fixed in review: none needed beyond the rustfmt commit.
- Open (not fixed):
  1. `Setup` picture failures (for example `Cache unavailable`, gh errors) still stay in `Checking`. The brief's examples (Outside viewer, download failure) don't cover them, so I left them unchanged. Coordinator to confirm whether they should offer Send back too.
  2. A mixed card (one `Retry` picture plus one `Trying`) is `MissingEvidence`, not `Checking`: the blocker wins, matching the existing local behaviour. Flagging in case you want loading to take precedence.
  3. The `Too large` / `Cannot decode` / `Not a GitHub picture` `Replace` reasons on pr-assets also now offer Send back. These all say "the coordinator must replace it", so this matches the ticket intent, but it is wider than the two examples in the brief. This is the `marked_pull::picture_reasons` change above.

## Remaining work

None for the ticket. Open items above need coordinator decisions.

## Try it

No user-facing browser check (`Browser checks: None`) and no preview unit was started. Evidence is the window test suite above. Walkthrough JSON not written, since the brief marked browser checks as none.

## Scratch sessions and windows

I started no terminals, child sessions or scratch windows. Nothing to `hc kill`.

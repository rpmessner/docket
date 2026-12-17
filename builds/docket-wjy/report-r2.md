# docket-wjy · Grouped step results

Captured: 1c1937b2ec5bd116ee19a7dfde5bf93d5a3cb497 aa42f85f0bd3f3ec02eb26167c14d0b9f29e2873

Your steps now groups failed deliveries by count. Expand one to Resend its saved outcome to the current coordinator or Clear only its receipt. The completed step stays in history. Successful sends name the actual destination. Sending, Retrying and Delivery uncertain offer neither action.

Branch `fix/docket-wjy-step-results`, clean, not pushed:
- `47e4d48499fee2e523c33fea634992187c096567` shared claim and durable delivery table
- `4a605a42fbd57432bea8a96d4b48ccb7d377d11e` Grouped controls, model and rendered tests
- `922d8f249bb04f16b355f683de877a076d3ff4ce` reconcile a stale Resend after another window clears

- `68d0fff607d8d54136e1df2fa3b31922c43165cd` merge integration 4f201419, including #307. No textual conflicts. The integration wake files are unchanged, and open steps retain the new chat control.
- `ab2f89be3cf96f57cb9cd1f51dead0b8432ae295` standalone test-only board_lanes.rs fix. Integration failed compilation at lines 111 (E0057) and 132 (E0061). The fixture callback now passes through seed_board to the tickets directory. Sent SHA separately for cherry-pick (#314). All 651 window tests passed on that commit.
- `23c1c33c226ba8aae370d5bb51b318ee7113b591` merge integration 22dd73b3 (#308, #309, #312, #313). No conflicts. First parent is the unchanged ab2f89be. 
- `aa42f85f0bd3f3ec02eb26167c14d0b9f29e2873` merge integration 1c1937b2 (#315, #316). No conflicts. Captured and gated tree `713a1efa3e10877f7629a66f9475d69cf24c9176` matches this commit.

## Evidence

The two-sender test initially counted 2 pastes instead of 1. The restart test initially failed at Resend; the offline window test reported `missing 1 result not delivered`. All pass now. Core tests cover concurrent destinations, reopen, interrupted and ambiguous sends, stale claims and Clear without changing the outcome. Rendered tests exercise count, selection, both actions, the last failure disappearing, keyboard traversal, Sending/Retrying and uncertainty. The isolated fake hc recorded exactly one send to t42 for each resent or replacement step originally asked by t99. The receipt named t42.

`builds/docket-wjy/evidence/manifest.json` in the main checkout pairs seven Request::Shot captures with the design-round today images. Recaptured on the 1c1937b2 merge tree in a fresh directory and replaced only the seven listed after files. All seven were byte-identical to the prior 22dd73b3 round. Both today images remain byte-identical to `05fc5026`. Compared decoded RGB against the Grouped mockups: the result areas are unchanged in all seven. The first changed row is at y=391 or below, where integration adds Chat about this to open steps and shifts history in split view. No scratch terminals or desktop windows started.

## Review notes

Reviewed in session against `1f3b796e262759a8baf5c5fbc0f505fea23f9df2`, then checked the integrated diffs against `4f201419`, `22dd73b3` and `1c1937b2`.

- Standards: ready. The durable table in `steps/delivery.rs` declares each pair; the existing window receipt machine schedules backoff. No new dependency, lint exception, ticket format or shared wake store change. Fixed lint findings and kept the checkbox focus assertions while traversing the new disclosure.
- Spec: ready. No route fallback or reconstruction from completed steps. Resend reads the saved outcome, not the private decline reason. Only failed receipts permit actions. The owner Mac install check remains outside this build.
- Risk: fixed a stale Resend masking another window's Clear with local uncertainty. `stale_resend_yields_to_another_windows_clear` passes. Safety fact (level 4): `advance` compares the exact prior receipt including attempt number under `Repository::with_store` before a paste; the lock is released before hc. `one_paste_across_senders`, `restart_resend_and_clear` and `interrupted_or_ambiguous_claim_cannot_rearm` all passed. The new `<id>.receipt` files live alongside `.json` steps, outside the step reader's extension filter. A claim interrupted before acknowledgement deliberately blocks replay even if nothing was sent. No critical or important findings open.

## Try it

Native GPUI, no web preview, URL, unit, database, browser walkthrough or video. From this worktree run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 DOCKET_STEP_SHOTS=~/dev/utils/docket/builds/docket-wjy/evidence mise exec -- cargo test -p docket-window --locked --lib step_results::grouped`. It seeds temporary Harbor repos and runs the real controls offline and with a replacement coordinator. Open `failed-1198.png`, then `resent-1198.png` and `cleared-1198.png`: five failures become four, only Resend names t42, and Completed steps stays at five. `replacement-1198.png` shows a separate sixth completion delivered to t42.

## Remaining work

Coordinator publication. Combined build with docket-f0l and docket-lqi.25 passed. Verification is pinned to 1c1937b2 plus this branch, not later changes on the moving integration ref. Check work_mac only through the approved routine. Old in-memory failures may disappear on install; no safe way to infer failed sends from historical completions alone. No live Mac diagnosis or deployment performed.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on the merged tip (`/tmp/wjy-1c1937b2-gate.log`). Core 103 passed, window 654 passed, no failures. CLI fixture printed missing evidence/recommendation warnings. Main checkout `docket check`: valid, no errors, 1 unrelated warning. Base diff `--check` clean.

```text
text guard ok (1101 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.318s

OK
.............................
----------------------------------------------------------------------
Ran 29 tests in 0.087s

OK
```

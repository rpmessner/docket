# docket-wjy · Grouped step results

Captured: 7c5c9450d97f17372f8ccf8cbabefc59e30115af 16558a4c8c89125b6da97d60248924052545d7b9

Head: `16558a4c8c89125b6da97d60248924052545d7b9` (clean, not pushed)

Your steps now groups failed deliveries by count. Expand one to Resend its saved outcome to the current coordinator or Clear only its receipt. The completed step stays in history. Successful sends name the actual destination. Sending, Retrying and Delivery uncertain offer neither action.

Branch `fix/docket-wjy-step-results`, clean, not pushed:
- `47e4d48499fee2e523c33fea634992187c096567` shared claim and durable delivery table
- `4a605a42fbd57432bea8a96d4b48ccb7d377d11e` Grouped controls, model and rendered tests
- `922d8f249bb04f16b355f683de877a076d3ff4ce` reconcile a stale Resend after another window clears

- `68d0fff607d8d54136e1df2fa3b31922c43165cd` merge integration 4f201419, including #307. No textual conflicts. The integration wake files are unchanged, and open steps retain the new chat control.
- `ab2f89be3cf96f57cb9cd1f51dead0b8432ae295` standalone test-only board_lanes.rs fix. Integration failed compilation at lines 111 (E0057) and 132 (E0061). The fixture callback now passes through seed_board to the tickets directory. Sent SHA separately for cherry-pick (#314). All 651 window tests passed on that commit.
- `23c1c33c226ba8aae370d5bb51b318ee7113b591` merge integration 22dd73b3 (#308, #309, #312, #313). No conflicts. First parent is the unchanged ab2f89be.
- `aa42f85f0bd3f3ec02eb26167c14d0b9f29e2873` merge integration 1c1937b2 (#315, #316). No conflicts. Captured and gated tree `713a1efa3e10877f7629a66f9475d69cf24c9176` matches this commit.

- `41d7a356545c84b263a4b86de6dbe32b3b1870a1` merge integration 3c004120 (#302, #317). No conflicts. The first gate exposed a race recording delivery.
- `767f0e9c8706f0140dc2b024b4926a82f02125cd` docket-wjy: serialize step receipts on the common lock so a racing sender cannot block delivery confirmation. Separate fix and deterministic regression test.
- `a6229ac67a468cae594ce665093d4ed8bf1a6465` merge integration 20811954 (#306). No conflicts.
- `71b7585a` merge integration 4b7b2769 (#322). No conflicts.
- `286886e08a82369d6fa09335da62f6b298de6ec1` merge integration b110f3ee (#323–#326). No conflicts.
- `ceb2365e` update Captured in `builds/docket-wjy/pr.md` for b110f3ee.
- `309debf49ecdc648060dedce496f563fa2947b31` merge integration 2747bdf2 (#327). No conflicts.
- `4db8b0be71722052101c35cde096c1e5a0262002` update `Captured:` in `builds/docket-wjy/pr.md` for 2747bdf2.
- `16558a4c8c89125b6da97d60248924052545d7b9` merge integration 7c5c9450 (#328, #329). No conflicts (`pr.md` untouched).

## Evidence

The two-sender test initially counted 2 pastes instead of 1. The restart test initially failed at Resend; the offline window test reported `missing 1 result not delivered`. The first integrated gate counted one paste but failed on its saved status. The new `racing_sender_cannot_block_the_winners_final_write` held the checkout lock while t99 competed and t42 acknowledged. Before the fix, `.foreman-write-lock` returned AlreadyExists and the reopened receipt said Sending. After the fix, no second paste occurred and the reopened receipt said Delivered to t42. All four delivery tests passed in 50 consecutive runs and in the full gate. Core tests cover concurrent destinations, reopen, interrupted and ambiguous sends, stale claims and Clear without changing the outcome. Rendered tests exercise count, selection, both actions, the last failure disappearing, keyboard traversal, Sending/Retrying and uncertainty. The isolated fake hc recorded exactly one send to t42 for each resent or replacement step originally asked by t99. The receipt named t42.

`builds/docket-wjy/evidence/manifest.json` in the main checkout pairs seven Request::Shot captures at `16558a4c8c89125b6da97d60248924052545d7b9` with seven distinct `before-*.png` captures at base `7c5c9450d97f17372f8ccf8cbabefc59e30115af` (14 distinct PNGs, no reused before file). Picture paths to push:
- `~/dev/utils/docket/builds/docket-wjy/evidence/manifest.json`
- `~/dev/utils/docket/builds/docket-wjy/evidence/before-failed-658.png`
- `~/dev/utils/docket/builds/docket-wjy/evidence/failed-658.png`
- `~/dev/utils/docket/builds/docket-wjy/evidence/before-failed-1198.png`
- `~/dev/utils/docket/builds/docket-wjy/evidence/failed-1198.png`
- `~/dev/utils/docket/builds/docket-wjy/evidence/before-resent-658.png`
- `~/dev/utils/docket/builds/docket-wjy/evidence/resent-658.png`
- `~/dev/utils/docket/builds/docket-wjy/evidence/before-resent-1198.png`
- `~/dev/utils/docket/builds/docket-wjy/evidence/resent-1198.png`
- `~/dev/utils/docket/builds/docket-wjy/evidence/before-cleared-1198.png`
- `~/dev/utils/docket/builds/docket-wjy/evidence/cleared-1198.png`
- `~/dev/utils/docket/builds/docket-wjy/evidence/before-replacement-658.png`
- `~/dev/utils/docket/builds/docket-wjy/evidence/replacement-658.png`
- `~/dev/utils/docket/builds/docket-wjy/evidence/before-replacement-1198.png`
- `~/dev/utils/docket/builds/docket-wjy/evidence/replacement-1198.png`

No scratch terminals or desktop windows started.

## Review notes

Reviewed in session against `1f3b796e262759a8baf5c5fbc0f505fea23f9df2`, then checked the integrated diffs against `4f201419`, `22dd73b3`, `1c1937b2`, `3c004120` and `20811954`.

- Standards: ready. The durable table in `steps/delivery.rs` declares each pair; the existing window receipt machine schedules backoff. No new dependency, lint exception, ticket format or shared wake store change. Fixed lint findings and kept the checkbox focus assertions while traversing the new disclosure.
- Spec: ready. No route fallback or reconstruction from completed steps. Resend reads the saved outcome, not the private decline reason. Only failed receipts permit actions. The owner Mac install check remains outside this build.
- Risk: fixed a stale Resend masking another window's Clear with local uncertainty. `stale_resend_yields_to_another_windows_clear` passes. Safety fact (level 4): `advance` compares the exact prior receipt including attempt number under `Repository::with_common_store_lock` before a paste; the lock is released before hc. Receipt writes now take only the blocking common-directory lock. All other `with_store` callers still take the checkout lock first, then the same common lock. The new `<id>.receipt` files live alongside `.json` steps, outside the step reader's extension filter. A claim interrupted before acknowledgement deliberately blocks replay even if nothing was sent. The receipt finalization race is fixed. No critical or important findings remain open.

## Try it

Native GPUI, no web preview, URL, unit, database, browser walkthrough or video. From this worktree run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 DOCKET_STEP_SHOTS=~/dev/utils/docket/builds/docket-wjy/evidence mise exec -- cargo test -p docket-window --locked --lib step_results::grouped`. It seeds temporary Harbor repos and runs the real controls offline and with a replacement coordinator. Open `failed-1198.png`, then `resent-1198.png` and `cleared-1198.png`: five failures become four, only Resend names t42, and Completed steps stays at five. `replacement-1198.png` shows a separate sixth completion delivered to t42.

## Remaining work

Coordinator publication. Verification is pinned to 7c5c9450 plus this branch (`16558a4c8c89125b6da97d60248924052545d7b9`). Check work_mac only through the approved routine. Old in-memory failures may disappear on install; no safe way to infer failed sends from historical completions alone. No live Mac diagnosis or deployment performed.

## Final gate

`python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-wjy --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` from `~/dev/utils/docket` exited 0 (`check_gate docket-wjy: ok`, `gates fix/docket-wjy-step-results: ok`), recorded in `builds/docket-wjy/gates.json` for base `7c5c9450d97f17372f8ccf8cbabefc59e30115af` and tip `16558a4c8c89125b6da97d60248924052545d7b9`.

```text
text guard ok (1132 tests, 0 expectations)
............
----------------------------------------------------------------------
Ran 12 tests in 0.570s

OK
.............................
----------------------------------------------------------------------
Ran 29 tests in 0.070s

OK
```

# docket-p9m.25 build report

The full gate passed on `8f41440c84a63d12b86d9d53bf7e86d726697cd9`. The worktree is clean. Nothing was pushed.

## Both failures start at #547

A first-parent `git bisect` marked a revision bad only after both exact tests reproduced their reported failures. The immediate first parent of #547 passed both tests.

| Main revision | Fitted-card padding | Local send-back |
| --- | --- | --- |
| `7a422b75` (assigned base) | Fails: no `pull reason` | Fails: no `sent to River lead` text |
| `48cbad83` (#552) | Same failure | Same failure |
| `7d57b389` (#548) | Same failure | Same failure |
| `b8a4989c` (#547, docket-p9m.23) | Same failure | Same failure |
| `403d9d47` (#545, first parent of #547) | Passes | Passes |

Merge #547 (`b8a4989cc4726b5425828a5c1d11aab65ba36483`) replaced the delivered card's reason line with a receipt and an “Already sent back / Needs new commit” footer. That approved design wins over the old text assertions. It does not change the fitted-card padding requirement or send-back routing. On the red revisions, the local send-back test reached its final text assertion after verifying both the recorded recipient and the guarded send to `t42`.

## What changed

- `crates/docket-window/src/input_tests/pull_buttons/fitted.rs` still requires exactly 12 px of padding at both widths, in one project and in All projects. For a delivered card, it measures below the current footer buttons instead of the deleted line.
- `crates/docket-window/src/input_tests/wake/send_back.rs` requires exactly one saved record for River lead and one guarded send to `t42`. It checks the recorded time and conflict text in the receipt, the new footer, and the absence of Send back and Send again.
- `crates/docket-window/src/pulls/view/actions.rs` adds two bounds markers through the existing test-only `hit!` macro. The released card's copy, layout, and behavior are unchanged.

## Evidence

The exact command returned 0 passed and 2 failed on the assigned base, then 2 passed and 0 failed after the fix:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-window --lib -- input_tests::pull_buttons::fitted::pull_card_ends_one_padding_below_its_content input_tests::wake::send_back::send_back_reaches_local_coordinator_when_an_unrelated_terminal_exits
```

The broader run with `input_tests::pull_buttons input_tests::wake::send_back` passed all 61 tests on the committed source. `docket check` reported valid with no errors and existing warnings.

## Review notes

- Standards: No open findings. The diff stays in scope and uses the existing offscreen bounds mechanism. Format and whitespace checks passed.
- Spec: No open findings. The tests keep the fitted-card padding and local send-back guarantees, and check the approved receipt. The full gate covers the neighboring Board card-gap behavior. No live desktop or coordinator delivery was exercised; the offscreen tests drive the real card with a stub Herdr client.
- Risk: No persistence, wire format, public API, shared configuration, or concurrency changes. The new markers compile out of the shipped window.

## Final gate

Started from the main checkout in `t7d9`. The gate ran in the build worktree and recorded one command at the passing head `8f41440c84a63d12b86d9d53bf7e86d726697cd9`:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh
```

The terminal exited 0 and printed `check_gate docket-p9m.25: ok` and `gates fix/docket-p9m.25-main-red: ok`. The receipt is `builds/docket-p9m.25/gates.json`. No remaining build work.

Command terminals `t7cn`, `t7cs`, `t7cv`, `t7cw`, `t7cy`, `t7d1`, `t7d4`, and `t7d9` have all exited. No child agent sessions or preview windows were opened.

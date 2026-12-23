# docket-nwi.15: slot verifier built; final gate blocked

**Partial.** `verify-slots.sh` passes on `3cb9e81c1a22a5b3b602d178423cb074b20e8bcf`, including a pinned product counterexample. The workspace gate failed on two window tests that the coordinator confirmed also fail on main. Rerun both gates after docket-p9m.25 merges. No production slot behavior changed.

## What changed

- `.agents/skills/verify-slots/` runs five opt-in breadth-first searches against the real slot read and replay. It checks the capacity bound after each step, including between reads. The model runs two project coordinators and a window reader, retaining the launcher's grant ID across reads, expiry, and successful redemption. It counts working turns from the model, even when Docket later calls one ungranted.
- `crates/docket-cli/tests/slot_lock.rs` uses a fake Herdr scan handshake to check the real CLI's lock and history append, including an overlapping window read. A third test reproduces the startup gap through the real CLI with fake Herdr replies.
- The saved patch became `0fd57dc30d7d5ed164c6321cd4bf249a33fa3976`. The cherry-pick conflicted in `crates/docket-core/src/slots/reading.rs` only: kept `mod collision_model` and added the test-only `mod capacity_model`. The first hook refused the old `docket-yvy` Visual change text; as directed, took the existing main copy. The merge of `7a422b75ccd0770afece2a6110f3cbfde73ea1b8` (`cb77a490b40af75fd835fbde7367989b6686d8d5`) had no conflicts. Against that merged main, the diff stays in the six allowed paths and has no ticket diff. Both temporary slot-count mutations and the ID mutation are restored; `reading.rs` differs from main only by the test module declaration.

## New known gap: no status → idle → working on turn zero

1. Total is one. Apple redeems its new-build grant and opens a labelled terminal with no agent status. A reader logs `Started` and counts it as running.
2. The terminal reports `Idle` with the same address, creation time and turn zero. A reader logs `Freed` for Apple, then grants Pear the only slot.
3. Apple's same turn reports `Working`. Both concurrent CLI capacity reads count Apple as running and now mark it ungranted. Pear's own read still lists its live grant. One running plus one granted exceeds one, even though Apple redeemed correctly.

`turn_evidence` accepts the labelled no-status terminal as working (`reading.rs:1108`); `event` then handles idle while `Running` as `Freed` (`reading.rs:631`). The opt-in model pins the nine-step shortest overflow and the CLI test at `slot_lock.rs:289` pins the two read results. The CLI replay uses fake Herdr; no claim about how often production reports this transition.

The original docket-nwi.25 self-fix and docket-nwi.27 idle-first regressions pass. The full CLI slot suite also passed docket-nwi.32's `a_released_self_slot_is_free_after_its_terminal_closes`. The new model requires refusals for both lapsed and replaced grant IDs, and the CLI slot suite passed its held/expired reassignment cases. The old .32 and .33 known-gap assertions are not retained.

## Seeded checks

Each edit was made separately in `reading.rs`. Each focused Cargo test ran with `DOCKET_CAPACITY_EXHAUSTIVE=1` and exited 101 on an assertion, not a compile error. After restoring all three, the full skill script passed again.

| Mutation | Search and shortest trace |
| --- | --- |
| Omit `Granted` in `slot_use` | `two_readers_one_slot`, `t7cf`: Docket ready → read grants Docket → Skills ready → another read grants Skills. `2 slots held with a total of 1`. The first run (`t7cd`) found the earlier free-count mismatch; the verifier now reports the shortest actual overflow in preference to that undercount. |
| Omit `Launching` in `slot_use` | `two_readers_one_slot`, `t7ch`: Docket ready → coordinator reads grant → Skills ready → Docket redeems, and that read grants Skills. Docket has not opened the terminal yet; `2 slots held with a total of 1`. |
| Drop the ID check, retain the job check in `prepare_redemption` | `lapsed_grants_and_failed_launches`, `t7cj`: Docket ready → coordinator reads ID 3 → five minutes → five minutes → window lapses ID 3 → old ID refused, but coordinator's read lifts the pause and grants a replacement → retry of ID 3 succeeds. `redeemed without the live grant ID and job`. |

## Review notes

- **Standards:** Reviewed against brief base `3e2e00f5c2f8f61469af7e5704ff84ddb433b1c9`, separating the authorized main merge at `7a422b75`. Fixed the saved ignored-test and runner setup, and focused Clippy findings without lint exceptions. `git diff --check` and `docket check` passed. No new production state machine, config, or format change; the model drives the existing lifecycle table.
- **Spec:** All five bounds reached required lifecycle milestones. The four ordinary bounds held; the fifth pins the new startup overflow. The known gap is open and product repair is outside this ticket. The searches are bounded (one or two slots, at most three tickets); enforcement and Git/forge freshness belong to `verify-collisions`, not this search.
- **Risk:** The only source hook is `#[cfg(test)]`, and the binary fixtures run with scratch HOME, XDG state, and fake Herdr. Load-bearing lock ordering was exercised at the real CLI boundary, not inferred from source. No live Herdr replay, settings changes, or arbitrary OS schedules were checked. The final workspace failure is open; no window code changed.

## Gates and remaining work

- Restored verifier (`t7cp`): **75,284 states, 491,152 transitions, 16,633 projection audits** across five searches; five model and three CLI tests passed. Focused Clippy passed. The existing CLI slot suite ran 96 tests, all passed (`t7c4`). `scripts/guard-text.sh` passed with zero expectations. `docket check` in the main checkout was valid with zero errors and existing warnings.
- Final wrapper (`t7cr`) at `3cb9e81c1a22a5b3b602d178423cb074b20e8bcf` printed `check_gate docket-nwi.15: ok`. The verifier command passed; the second gate exited 101 during `cargo test --workspace --locked`. The window suite reported 1,103 passed, 2 failed: `input_tests::pull_buttons::fitted::pull_card_ends_one_padding_below_its_content` (`missing pull reason`) and `input_tests::wake::send_back::send_back_reaches_local_coordinator_when_an_unrelated_terminal_exits` (missing sent-to-River-lead receipt). [Gate log](gate-fail-1.log); no passing `gates.json`. Per coordinator, main has the same failures; docket-p9m.25 owns their fix. No narrow rerun or workspace edits for those failures.
- After docket-p9m.25 merges, integrate the coordinator's pinned tip and run these same two gates on the new HEAD:

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.15 --gate-timeout 7200 --gate 'env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-slots/verify-slots.sh' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Build-owned command terminals: `t7bz`, `t7c3`, `t7c4`, `t7c8`, `t7cb`, `t7cc`, `t7cd`, `t7cf`, `t7ch`, `t7cj`, `t7cm`, `t7cp`, `t7cr`. No test agents, browser, preview, or manually opened window. No push or PR.

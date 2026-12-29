# docket-nwi.52: startup slot fixed; workspace gate blocked

**Partial.** The slot verifier passed on `264a67ea4e9c66e69918cb3083f129af5431b49f`. The workspace gate failed on the two window tests already known to fail on the brief's base. No window code changed.

## What changed

A terminal that proves a redeemed launch but has no agent status on turn zero now enters the existing `Starting` state, not `Running`. The reader records the terminal identity and keeps the same slot when that turn reports idle. A later `Working` report for the same turn continues the launch without an ungranted warning. When the raw terminal count already includes the no-status terminal, slot accounting does not count its startup reservation again. A build observed working still frees the slot when it goes idle. The coordinator approved a read-only `initial_unreported_turn` accessor in `crates/docket-core/src/herdr.rs`; it does not change Herdr build classification. All policy stays in `slots/`.

## Red and green

- **Red (`t7fb`):** After flipping expectations, `bare_then_idle_keeps_a_redeemed_slot` found the nine-step overflow: idle logged `Freed`, the reader granted the only slot to Skills, and Docket then started working on the same turn. `startup_idle_keeps_the_redeemed_slot` failed through the real CLI because the idle read granted Pear the only slot.
- **Green:** Both tests pass. `idle_after_working_frees_the_slot` passed before and after the fix. `only_turn_zero_without_status_is_initial_unreported_evidence` passed through `Snapshot::live_build_turns`, including negative cases for a later turn and reported idle, working and unknown statuses.
- The full capacity verifier covered 76,332 states, 497,712 transitions and 16,854 projection audits over five searches, plus four CLI tests. The new two-slot startup case also caught a seeded double count (`free is 0, expected 1`, `t7gb`). The three existing seeds still fail as intended: omitted grant (`t7g4`), omitted launch (`t7g8`), and accepted stale ID (`t7g9`). All four mutations were restored.
- Focused Clippy, 96 CLI slot tests, 26 history tests and 14 exhaustive collision tests passed (`t7gk`, `t7gy`). The collision run preceded restoration of the existing public lifecycle event/effect names; focused checks ran again after that restoration. `docket check` was valid with existing warnings.

## Review notes

- **Standards:** Reviewed against `7a422b75ccd0770afece2a6110f3cbfde73ea1b8`, separating the requested verifier merge. Kept state transitions in the lifecycle table and retained the existing public lifecycle names. Replaced an untyped test JSON field flagged by Clippy with `serde::de::IgnoredAny`. No remaining findings.
- **Spec:** The exact startup sequence retains one slot, and actual work can release it. No change to grant IDs, expiry, redemption or collision admission. Out-of-protocol starts are outside the bound.
- **Risk:** No new journal fields or line types; separate CLI processes exercise replay across each observation. The two-slot search checks that a no-status startup does not consume a second slot. Live Herdr and mixed old/new readers were not tested. A pre-fix reader still has the old startup logic, so the bound assumes all slot readers run the fix.

## Final gate and remaining work

Ran once in `t7gz` from the main checkout:

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.52 --gate-timeout 7200 --gate 'env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-slots/verify-slots.sh' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

`check_gate docket-nwi.52: ok`. The verifier exited 0; workspace format and Clippy passed. `cargo test --workspace --locked` stopped at the window suite (1,103 passed, 2 failed): `input_tests::pull_buttons::fitted::pull_card_ends_one_padding_below_its_content` (missing pull reason) and `input_tests::wake::send_back::send_back_reaches_local_coordinator_when_an_unrelated_terminal_exits` (missing River lead receipt). [Gate log](gate-fail-1.log). No passing gate receipt. Rerun both commands on the coordinator's next pinned tip after docket-p9m.25 lands; no changes to those tests in this build.

Commits: verifier merge `33439333`, fix `930b879183005af06692814562bdf847492ac803`, verifier reference `264a67ea4e9c66e69918cb3083f129af5431b49f`. Worktree clean. No push or PR.

Build-owned command terminals, all exited: `t7fb`, `t7fz`, `t7g4`, `t7g8`, `t7g9`, `t7gb`, `t7gd`, `t7gk`, `t7gy`, `t7gz`. No test agents, preview or scratch window.

# docket-nwi.53: Withdraw a finishing slot ask

## What changed

`docket slot withdraw TICKET JOB` takes a matching finishing ask out of the queue. If the grant is live and unused, the same locked read returns the slot and ranks the next job. A held ask is withdrawn too, so lifting the hold does not bring it back. A missing or mismatched ask exits 2 and records no withdrawal. A redeemed slot stays occupied; the refusal points to `slot launch-failed` or `slot release`, as appropriate.

The lifecycle table owns the transition. The journal writes one `freed` row tagged `withdrawn: true`. Older readers still replay that row as stopped, and new capacity reports also end the withdrawn wait. A withdrawal releases only the unused reservation, never a prior build's collision claim.

## Evidence

The six tests below run separate CLI processes against scratch repos. All six passed on the restored code (`--test slots withdraw_`), and the full focused `--test slots` run passed 105 tests.

| CLI test | Red evidence |
| --- | --- |
| `withdraw_removes_a_waiting_fix_round` | The base CLI rejected `withdraw` as an unknown command. |
| `withdraw_returns_an_unused_grant_to_the_next_job` | The waiting-only implementation refused the live grant. The green test also rejects redemption of the old grant ID. |
| `withdraw_refuses_a_redeemed_fix_round` | The refusal did not name `launch-failed` and `slot release`. The green test covers both launch and self redemption. |
| `withdraw_refuses_without_a_matching_ask` | With the mismatch guard seeded to succeed, the command exited 0 instead of 2. |
| `withdraw_replays_once_across_processes` | With the withdrawal journal write omitted, the next process still showed the grant. The green test checks one withdrawal row after a retry and allows a fresh ask. |
| `withdraw_takes_back_an_ask_while_the_ticket_is_held` | The implementation refused the held ask before the dormant transition was added. |

`finishing_rounds_and_self_builds` reached 994 states and 7,730 steps, with 269 projection audits. It requires a waiting withdrawal, a granted withdrawal, and an active withdrawal refusal. All three verify-slots seeds failed as intended: an uncounted grant, an uncounted launch, and a stale ID accepted on redemption. The seeds were reverted before the gates.

`withdrawing_a_finishing_grant_releases_only_its_reservation` passed with collision enforcement and stale Git evidence. `a_withdrawn_wait_does_not_count_as_idle_demand` passed. All three lifecycle spec, matrix, and diagram tests passed. `docket check` found no errors.

## Review notes

- Standards: Fixed `act` and the model search exceeding the function length lint. The first full gate also caught a missing second help example; `every_parser_entry_has_help_examples_and_all_its_flags` passed after the fix. No open findings.
- Spec: The six CLI regressions cover the brief, including exact job matching, immediate reranking, refusal after redemption, and replay. No window, expiry, or PR-head behavior changed. No open findings.
- Risk: The real CLI rejects a stale grant ID and keeps a redeemed slot occupied. The collision trace verifies that replay clears the reservation but retains the earlier started claim. Older binaries decode `freed` and stop offering the job, but their historical capacity reports do not read the optional flag and can overcount idle demand after a waiting ask is withdrawn. Mixed-version binaries were not run together. No open Critical or Important findings.

Sibling `docket-nwi.46` overlaps `crates/docket-core/src/slots/reading.rs`, `crates/docket-core/src/slots/history.rs`, and `crates/docket-cli/tests/slots.rs`. I did not merge its branch. Possible follow-up: take back an obsolete finishing ask when the PR head moves. This build leaves withdrawal explicit.

## Final gate

Commits: `e8643d57e5d930c94a11a84893e5ea4a8535abb2` and `d6ac6867eb3f580071cc42478aef7959a3ff08b6`. Passing HEAD: `d6ac6867eb3f580071cc42478aef7959a3ff08b6`. The first gate (`t7nq`) failed the help example test; the rerun (`t7pn`) exited 0 and printed `gates feat/docket-nwi.53-slot-withdraw: ok`. `builds/docket-nwi.53/gates.json` records all three exit codes as 0 on that HEAD. The worktree is clean. No scratch windows or child agent sessions were started.

```sh
cd ~/dev/utils/docket
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.53 --gate-timeout 7200 \
  --gate 'env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-slots/verify-slots.sh' \
  --gate 'env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh' \
  --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

## Try it

From the build worktree, run the scratch-repo CLI tests without touching the machine's live queue:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-cli --no-default-features --locked --test slots withdraw_
```

Expect six passes. This is CLI-only; no preview, database, or recording applies.

## Summary

```text
docket slot withdraw TICKET JOB
  waiting ask           -> removed from the queue
  live, unused grant    -> slot returned; next job ranked in the same read
  held ask              -> withdrawn; lifting the hold doesn't bring it back
  redeemed grant        -> refused: use slot launch-failed or slot release
  no matching ask       -> refused (exit 2)
```

Tickets: docket-nwi.53
Design: None: nothing a user sees changes.

`docket slot withdraw TICKET JOB` takes a matching finishing ask out of the queue. If the grant is live and unused, the same locked read returns the slot and ranks the next job. A held ask is withdrawn too, so lifting the hold does not bring it back. A missing or mismatched ask exits 2 and records no withdrawal. A redeemed slot stays occupied; the refusal points to `slot launch-failed` or `slot release`, as appropriate.

The lifecycle table owns the transition. The journal writes one `freed` row tagged `withdrawn: true`. Older readers still replay that row as stopped, and new capacity reports also end the withdrawn wait. A withdrawal releases only the unused reservation, never a prior build's collision claim.

## Try it

From the build worktree, run the scratch-repo CLI tests without touching the machine's live queue:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-cli --no-default-features --locked --test slots withdraw_
```

Expect six passes. This is CLI-only; no preview, database, or recording applies.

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

## Merge Danger

**Door:** two-way

The journal gains no new line type: a withdrawal is a `freed` row tagged `withdrawn: true`, which older readers replay as stopped.

**Blast Radius:** slots

Every repo's builds share the slot queue; a withdrawal frees only an unused reservation, never a started build's claim.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

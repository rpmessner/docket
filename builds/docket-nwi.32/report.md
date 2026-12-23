# docket-nwi.32 build report

Implemented and committed as `22e09f2b2b936b5a61aae853bd7696226e598f36` on `fix/docket-nwi.32-self-release` (base `29730edbf4c0191cd17c404208c147a63857b16d`). **Closeout gate blocked by the known baseline failure; no passing full-gate receipt.**

## What changed

- `crates/docket-core/src/slots/reading.rs`: an ungranted turn can keep job kind `self` in replay, but it cannot own a self slot. The shared ownership predicate now distinguishes it from a self start that consumed a grant. Working turns are still counted and warned about. When the turn stops, the existing `Freed` transition runs; no ranking rule, history format, or admission check changed.
- `crates/docket-cli/tests/slots.rs`: the regression runs the real binary in a scratch checkout with a fake Herdr roster. It takes the self slot, releases it while the labelled terminal is working, reads the ungranted turn, then removes the terminal and checks that `docket capacity` reports `running: 0, free: 1` with no ungranted turn.

## Evidence

- **RED / GREEN:** `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-cli --no-default-features --locked --test slots a_released_self_slot_is_free_after_its_terminal_closes`. RED in `t65s`: the post-close capacity assertion got `(Some(1), Some(0))` instead of `(Some(0), Some(1))`. GREEN in the all-slot run below and in the release branch's workspace gate before the unrelated boundary failure.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-cli --no-default-features --locked --test slots`: 59 passed. Includes normal self release, finishing self hold, enforced self redemption and claim retention, and concurrent readers with one free slot.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-core --locked slots`: exit 0; 10 slot unit tests passed and 7 release-model searches were ignored in this run.
- `timeout 900 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 bash .agents/skills/verify-collisions/verify-collisions.sh`: 8 passed, 0 failed, including overlap, grant revalidation and redemption searches. Compared the skill's sync paths against this worktree: only `reading.rs` differs, with the already-landed test module declaration and this ticket's ownership predicate. The model already keys on `record.ungranted` and its bounds contain no self jobs, so this run verifies the unchanged collision model behavior, not self release itself. Its two pinned known gaps remain as documented.
- `cargo fmt --all --check` and `git diff --check` passed. `docket check` in the main checkout returned valid with no errors (existing ticket warnings).

## Review notes

- **Standards — Ready; no findings.** The existing `Running + Freed => Stopped` transition still owns the lifecycle. The patch corrects the input to that transition and uses the same ownership predicate for standings. No new state, dependencies, or protected files. No unrelated code was reviewed.
- **Spec — Ready; no findings.** The real CLI red/green test covers release while working and return to `running: 0, free: 1` after close. It also asserts the working turn is counted once and flagged ungranted. No new grant path, output shape, or UI. The unmerged nwi.15 model was not run or imported.
- **Risk — Ready on the changed behavior; no findings.** The journal already persists whether the start was ungranted, so an existing journal with the leaked state can enter the same stop transition without migration. A self start that consumed its grant still holds without a terminal, and overlapping unpublished paths are still retained after release; the CLI slot tests exercise both. No change to the lock, ranker, or claim retention. The known workspace gate failure is unrelated but blocks a green receipt.

## Final gate

Ran from `~/dev/utils/docket` at HEAD `22e09f2b2b936b5a61aae853bd7696226e598f36`:

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.32 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Exact recorded command list attempted: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. Closeout exited 1 after the inner command exited 101. Output: `check_gate docket-nwi.32: ok`, then `test tests::host_protocol_stays_in_forge ... FAILED`. The log shows fmt and clippy completed, and the only failure was the inherited host-protocol assertion at `crates/docket-core/src/slots/reading/collision_model.rs:341`. The later gate steps did not run. Full output: `~/dev/utils/docket/builds/docket-nwi.32/gate-fail-1.log`. Stopped as instructed and notified the coordinator; rerun on a tip containing docket-p9m.19.9.

## Remaining work

- In the unmerged `wip/docket-nwi.15-slot-model` work, flip `found.stuck_self.is_some()` to `is_none()` in `fix_rounds_and_self_builds_without_a_clock` (`crates/docket-core/src/slots/reading/capacity_model.rs:1202` on that branch) and remove known gap 2 from `.agents/skills/verify-slots/SKILL.md` once that branch is updated and reverified. Neither file was copied or edited here.
- No preview or browser checks apply. No child agent sessions were started. Command-only Herdr terminals `t65r`, `t65s`, `t65v`, `t65y`, and `t66h` all exited; terminal removal belongs to the coordinator.

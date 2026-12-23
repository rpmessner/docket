# docket-p9m.19.16 build report

## What changed

The slot reader now ranks a verified replacement checkout as `new`, not as the preceding build's `fix_round` or `resume`. It uses the matching Dispatch preparation and checks the journal for an earlier build. It excludes that build's same-target history without dropping claims on other targets. A live fix round, a resume of the current build, and an already redeemed launch keep their existing treatment.

The clean replacement checkout contributes a complete, empty Git diff. That does not make a prose-only ticket a no-file job. [Collision spec decision 2](../../docs/specs/collision.md#decisions) says, “A section that is only prose is unknown.” Decision 3 says, “An unknown candidate alone may start with an unknown claim,” and, “If one side's footprint is unknown, serialize new file-editing builds on that target until there is a complete footprint or no other in-flight work for that target.” No admission policy changed. The `fm-0v5.8` shape receives a `new` grant with `unknown_footprint`, `candidate: true`, and `blockers: []`. The `docket-nwi.15` shape no longer carries its abandoned attempt's paths. The fixture pins the new declaration and the new checkout's commit, with no other paths.

## Evidence

- Red: `cargo test -p docket-cli --no-default-features --locked --test slots a_build_prepared_after` failed both original regressions before the production change. Both fixtures had free slots but no usable `new` grant.
- Red during risk review: `a_reported_build_prepared_before_the_journal_can_still_resume` got `new` instead of `resume`. The follow-up requires evidence of a build before the current preparation, rather than using a current finishing request as that evidence.
- Green: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-cli --no-default-features --locked --test slots` passed all 75 tests. Both replacements redeem as `new`; a subsequent same-terminal fix round remains `fix_round`. The tests also cover a mismatched checkout, a late revocation on the old job, a report-only resume, and two unknown candidates on the same target.
- `docket check` returned `valid: true`, with no errors and unrelated ticket warnings. The live wait history was read only. I did not launch either live ticket or open a preview.

## Review findings

- Standards: fixed lint findings by using typed journal fixtures, extracting the preparation check, and keeping replacement detection in the journal read rather than adding an out-of-table lifecycle transition. No open findings.
- Spec: the checkout observation and admission footprint remain separate. The two launch shapes, unknown admission rules, and a live fix round match the brief and the coordinator's clarification. No open findings. Records-path policy is outside this ticket.
- Risk: the replacement must match the recorded Git checkout and have evidence of a preceding build. The CLI tests exercise both sides of that boundary. Replay preserves project start history and grant IDs, and the change does not alter the journal schema. Fixed the report-only resume regression before the final gate. Unverified outside the fixtures: recovery of the two actual waiting tickets after deployment.

## Commits and gates

- `07a094b9` ranks replacement builds as new starts.
- `c4e7b03a1d8f5a3198ea33e94e1ef59c9022e676` preserves a resume requested after prepare. This is the passing HEAD; the worktree is clean. The review base was `58aa75d77bb3a2227f2b6c9503b8d426cc1a286f`.
- `closeout.py gate` ran the following commands in order and exited 0 on the retry at the same HEAD. The receipt is `builds/docket-p9m.19.16/gates.json`.

```sh
env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh
```

```text
check_gate docket-p9m.19.16: ok
gates fix/docket-p9m.19.16-rebuild-new: ok
```

The preceding run passed collision verification and stopped on the unchanged `docket-platform` test `checkout::tests::dock_missing_git_has_no_remote_but_brew_git_reads_the_tracked_one` (`None` instead of the expected fake Git URL). `gate-fail-1.log` records the failure. Both gates passed on the repeat. No platform files changed.

No build work remains. Publication and any live retry belong to the coordinator. Finished scratch command terminals: `t6ys`, `t6z1`, `t6z4`, `t6zb`, `t6zd`, `t6zf`, `t6zg`, `t6zh`, `t6zj`, `t6zk`, `t6zm`, `t6zn`, `t6zp`, and `t701`. No interactive test sessions or scratch windows were started.

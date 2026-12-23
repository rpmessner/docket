# docket-nwi.33 build report

## What changed

`docket slot redeem` now consumes the exact live grant under the machine lock in projects with and without collision enforcement. An expired, held, or replaced grant cannot authorize a launch. Both modes use the existing `Granted` to `Launching` transition. The slot stays reserved until Docket observes a matching Herdr turn or accepts `slot launch-failed`. Collision-enforced grants still recheck their pin, and the main merge preserves the new worktree check on collision-enforced launch failures.

Implementation: `3d57e53ed8fe1317dabbc45d995041c9f934175c`. Gated merge commit: `92e62ae526d39fc6256044118232f1fa4a77934f`, with main at `7db0b7b17d5e899adfb210d94a813d7c285d6ae9`. The worktree is clean. No push or PR from this build.

## Evidence

- Before the fix, the plain-project regression took the existing Dispatch path: with no redemption ID, it opened the terminal. Capacity then showed one running build marked ungranted and a second live grant under a total of one. The enforced regression confirmed that the old `admission.id` path already refused an expired grant. Its baseline failure was the missing common top-level `id`, not an admitted stale launch.
- `cargo test -p docket-cli --no-default-features --locked --test slots` with mise and the brief's job limits passed all 65 tests after the merge. The new cases cover a held grant, an expired enforced grant, and replay of a plain redeemed slot through cancellation and a matching labeled start. The replay test also refuses a second redemption and the previous ID after regrant. Focused Clippy passed with warnings denied. `docket check` reported `valid: true` with no errors.
- On the gated merge commit, `env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh` passed all 12 tests. All eight search bounds match the current skill. The unknown-footprint and late-launch-failure counts differ from the original brief's base because main merged docket-p9m.19.10 and docket-p9m.19.11. No search or count changed in this build.

## Final gate

From `~/dev/utils/docket`:

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.33 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Exit 0 at `92e62ae526d39fc6256044118232f1fa4a77934f`. `gates.json` records the one command above at that HEAD. Terminal `t6gw` printed `check_gate docket-nwi.33: ok` and `gates fix/docket-nwi.33-lapsed-launch: ok`. The earlier gate on the old base was stopped at the coordinator's request and is not passing evidence.

## Review notes

- Standards. The shared lifecycle table still owns transitions. Fixed Clippy findings on helper length, a wildcard enum match, and test assertions. No open findings.
- Spec. Both modes refuse a stale ID at redemption. No UI or launcher files changed. Dispatch adoption is outstanding, so the installed launcher was not verified end to end.
- Risk. The CLI replay test exercises the real journal and lock across separate processes. The new fields are additive, and enforced `admission` payloads are unchanged. Older Docket binaries cannot reconcile a pending plain redemption, so drain those launches before downgrading. A plain launch has no collision pin; its launcher must still prove no start before returning a slot. Existing tests pass for legacy observation and for enforced worktree refusal.

This build started no agent test sessions or windows. Finished command terminals: `t65w`, `t660`, `t663`, `t664`, `t66b`, `t66f`, `t66n`, `t66q`, `t66v`, `t66z`, `t673`, `t677`, `t67t`, `t6gm`, `t6gr`, `t6gs`, `t6gt`, `t6gw`, and `t6hd`.

## Remaining work

Update Dispatch before treating the machine limit as protected against this race. Before `hc run` or a finishing turn, call `docket slot redeem TICKET JOB GRANT_ID --json` in every ranked project. Read `JOB` and `GRANT_ID` from `granted[].job` and `granted[].id` in `docket capacity --json`. On success check `state=launching` and the returned `launch.ticket`, `launch.job`, and `launch.id`. Set `docket.launch=<launch.id>` on the Herdr terminal before starting the turn. Use `launch.admission.tip` only if `launch.admission` is present.

Keep the pre-command receipt and reconcile uncertain replies against `launching[].id` and Herdr. Call `docket slot launch-failed TICKET GRANT_ID --json` only if no start occurred and none can still occur. For ranked self starts add `--self` to `redeem` and check `state=running`, `job=self`, `ticket`, and the top-level `id`. The current Dispatch bypass for grants without `admission` remains until the skills coordinator changes it.

On `wip/docket-nwi.15-slot-model`, model redemption before opening the terminal. Then flip known gap 1: `careful_coordinators_keep_the_property_but_a_lapse_can_pass_the_total` in `capacity_model.rs` should require no over-total counterexample instead of the `.expect("a careful start can no longer pass the total: update the known gaps")` that pins one. This build did not import that work. The collision skill's stale-ID seed now targets the ID guard in `prepare_redemption`, not the old filter in `act`.

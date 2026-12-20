# docket-nwi.27: Keep the slot while a new build starts

## What changed

A granted new build first seen idle at turn zero now enters `Starting`. It consumes the grant but reserves the same slot: it is neither running nor eligible for another launch. The same terminal lifetime and turn can become working without a second Go-to-start sample or an ungranted warning. Done, blocked, and exit release the reservation; repeated reads of the exact idle turn keep it, with no timeout. Ranking tiers, grant kinds, and nwi.25's self-fix rule are unchanged.

The lifecycle table and its pinned matrix and diagram declare the new transitions. Wait history uses the existing `started` event and `terminal_turn` field to replay the reservation. `capacity --json` gets `free` from the same occupancy calculation that ranks grants. With the coordinator's approval, the prior idle-launch test now expects `free: 0`, not `free: 1`: the old assertion required the slot to be available while the launch could still use it. Its running, continuation, and subsequent-turn warning checks are unchanged.

## Evidence

**RED**, `t469`, exit 101 at base `9d4c274f` with the supplied nwi.15 test. Pear got the only grant at the idle read; both concurrent readers then counted Apple running and Pear's grant was still live. The supplied assertion failed at `total=1`. The test was run as supplied; only rustfmt line wrapping changed afterward.

```sh
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test --offline --locked -p docket-cli --no-default-features --test slots an_idle_launch_and_a_waiting_grant_share_only_one_slot -- --nocapture
```

**GREEN**, `t46g`: both idle-launch regression tests passed. The broader focused run (`t46n`) passed 275 tests, none ignored: 36 CLI slots, 195 core unit, 24 history, 3 lifecycle, and 17 rank. This includes nwi.25's self-fix replay and a new test that checks the reservation across repeat reads, then verifies it frees on each of done, blocked and exit.

```sh
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test --offline --locked -p docket-cli --no-default-features -p docket-core --lib --test slots --test slot_history --test slot_lifecycle
```

Focused Clippy (`t46q`), `git diff --check`, and `docket check --json` also passed. `docket check` reported existing unrelated warnings and no errors.

## Review notes

- **Standards — Ready.** Reviewed `9d4c274f...05125464`. The state-machine skeleton puts the new transitions and effects in `crates/docket-core/src/slots/lifecycle.rs:51–54`. The reader supplies turn evidence and applies the effects outside `step`. The matrix and diagram checks pass. No open findings; unrelated code outside the diff was not reviewed.
- **Spec — Ready.** The supplied CLI repro passes, the starting reservation releases on the approved observations, and the prior continuation and self-fix checks pass. No ranking or grant-kind changes. No browser or live-window check requested.
- **Risk — Ready for the tested path; proof level 4.** Both real CLI readers share the unchanged lock covering snapshot, replay, rank and append. The RED/GREEN test proves that a tracked same-turn launch occupies one slot across those reads, rather than freeing and reacquiring it. The reservation uses existing history fields and event names; older `freed` lines still replay using the previous continuation rule. This is not a repair for a grant already issued by an old binary, and mixed-version readers or idle terminals without usable turn identity were not tested as protected cases. Exhaustive verification belongs to nwi.15.

## Final gate

Passing HEAD: `05125464c327ecbc6f1e273b4110e31adb966c20`. The cached integration tip `9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc` was already an ancestor of HEAD and was unchanged after the gate. The worktree is clean.

From `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.27 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The two closeout script paths in the brief match. `gates.json` records the single gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` at exit 0 for that HEAD. Terminal `t46r` exited 0:

```text
check_gate docket-nwi.27: ok
gates fix/docket-nwi.27-idle-launch-slot: ok
```

No remaining build work. Build-owned command terminals `t469`, `t46g`, `t46n`, `t46q`, and `t46r` all exited. No child agents, previews, scratch windows, pushes, PRs or ticket status changes.

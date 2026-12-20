# docket-nwi.24: Merge and gate receipt

## What changed

- Merged integration at `fe67aacf` in `f72d5099`. That brought in #426, so the nwi.23 commits are now on both sides. The merge did not change any of the 12 files touched by `bf9af5ef`.
- Merged integration again at `7eb28887` in `d0cad506130044906847fa9c50a3e2851aecea3b` after #430 landed. Git merged the shared slot reader, history, and fixtures without conflicts or manual edits. The remaining change against integration is still `bf9af5ef`; #430's report-based release and nwi.24's terminal-turn matching coexist.

## Evidence

The merged head passed 272 tests: 33 CLI slot tests, 195 core unit tests, 24 history tests, 3 lifecycle tests, and 17 rank tests. Command terminal: `t3fy` (exit 0).

```sh
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-cli --no-default-features -p docket-core --locked --lib --test slots --test slot_lifecycle --test slot_history
```

- `a_fix_round_ended_between_reads_uses_its_grant` records `started` then `freed` at the expiry read, without a lapse or a project pause. The stopped round takes no running slot, and the next ticket gets a grant.
- `an_idle_launch_keeps_its_grant_for_its_first_working_turn` records the first working turn as a continuation, without an ungranted warning. A later ungranted turn still warns. The report test counts one Go-to-start sample.
- `a_self_fix_holds_its_slot_while_the_original_pull_is_open` keeps the slot occupied across readers despite the original open PR and old report. A new report frees it and lets the waiting project take the grant.
- `docket check --json` in the main checkout returned `valid: true` with zero errors and five unrelated warnings. `git diff --check HEAD^2..HEAD` passed. Checking the entire diff from `793ad202` found trailing blank lines in two unchanged upstream brief files, `builds/docket-6wr/brief-r3.md` and `builds/docket-nwi.14/brief-r3.md`.

## Review notes

### Standards

Ready. The lifecycle table declares the continuation and its refusals, and the golden matrix and diagram match. Following `state-machine-skeleton`, the slot reader supplies the evidence and applies the returned effects. Following `boundary-discipline`, `herdr.rs` interprets wire status and exposes typed turn evidence. No open findings. Unrelated integration changes were outside this review.

### Spec

Ready. The real CLI with fake Herdr fixtures verifies both ticket cases and #430's new-report behavior on the merged head. Design rounds and the existing running-count rules remain unchanged. No open findings. No UI or browser check was requested.

### Risk

Ready, proof level 4. Only a matching terminal address and creation time with an advanced turn can prove a stopped fix round ran. The reused-address CLI regression verifies that a replacement terminal cannot use the grant. The same tests prove that an idle launch continuation does not cover later turns. Both nwi.24 fields are optional in wait history and use existing event names. No new lock or write path. Older readers do not account for continuations, and grants already recorded without turn evidence cannot prove a missed round retroactively. The Herdr schema confirms that `turn` increments when status leaves `working`; the slot scenarios were not repeated on live agents.

## Final gate

From `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.24 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The two closeout script paths in the brief match. `builds/docket-nwi.24/gates.json` records the exact command list, `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, at exit 0. The receipt pins base `7eb28887a86cc6be8c6372b81724dcc1fb1d6542` and tested head `d0cad506130044906847fa9c50a3e2851aecea3b`. Final terminal `t3fz` exited 0:

```text
check_gate docket-nwi.24: ok
gates feat/docket-nwi.24-round-grants: ok
```

The remote integration tip moved to `7a8bc2ed66e4879d6cd71d016e8c9fdc9365f30e` during the final gate. As directed, I left that move for the coordinator to handle at publication. No further build work remains at the tested head. All command terminals exited (`t3f1`, `t3f2`, `t3fy`, `t3fz`). No child agents, previews, pushes, PRs, or ticket status changes.

# docket-nwi.35 — Merge-main round

Merged cached `origin/main` at `a515236565aa4e19d0a5eee2fd3be231c02a3e42` (PR 506) into the accepted branch with an ordinary two-parent merge, `41b6003f210f7d1be23525c654f79ab49a3f46de`. The cached ref already held the requested SHA, so no fetch was needed. No conflicts or hand edits. `git range-diff` matched all six accepted feature commits unchanged. Worktree clean; nothing pushed.

## Verification

- `cargo test -p docket-core --locked --lib contract`: 3 passed.
- `cargo test -p docket-cli --no-default-features --locked --test contract --test slots --test updater`: 3 contract tests, 59 slots tests, and the updater integration suite (42 scenarios) passed.
- `python3 -m unittest discover -s scripts -p test_consumer_install.py`: 5 passed. `python3 -B -m unittest discover -s scripts/mac`: 36 ran, 1 platform skip.
- `docket check`: valid, no errors, existing ticket warnings. No live Mac, enrolled-machine, or desktop-window check.
- Initial full gate (`t6cr`, `gate-fail-6.log`) reached the window suite then failed on OS resource exhaustion (`EAGAIN` during process/thread creation). After the coordinator cleared the leaked tasks and authorized a retry, the identical full gate passed on unchanged HEAD in `t6f9` (exit 0):

```text
check_gate docket-nwi.35: ok
gates feat/docket-nwi.35-consumer-contract: ok
```

Exact recorded command list, one entry: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. Run from the main checkout with `timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.35 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. `builds/docket-nwi.35/gates.json` records exit 0 for HEAD `41b6003f210f7d1be23525c654f79ab49a3f46de` against base `a515236565aa4e19d0a5eee2fd3be231c02a3e42`.

Finished command terminals: `t6cq`, `t6cr`, `t6f9`. No interactive test sessions or windows started.

## Review notes

- **Standards:** No new findings. Reviewed the merge against the brief base and checked the feature diff against the merged main. No protected paths changed in this round.
- **Spec:** No new findings. Accepted implementation and contract v1 are unchanged; focused tests passed on the merge.
- **Risk:** Upstream added collision tests but did not change the published consumer fields; the slot and updater suites passed. Rollout order still matters because old schedulers and raw Cargo installs do not enforce the contract. Foreman remains follow-up. No code work remains in this round.

## Rollout and protected files

Skills must verify the dispatcher against v1 and install `{"version":1}` at `~/.config/docket/consumer-contract/launcher.json`. Dotfiles must verify the guard against v1 and install `{"version":1}` at `~/.config/docket/consumer-contract/guard-hook.json`; use `python3 scripts/install.py` for its Linux install task and `scripts/mac/install.sh` for the paired Mac install. Install both declarations before installing Docket v1 on the publishing desktop. Update each enrolled scheduler checkout to the checking implementation before publishing the first v1 receipt. Neither consumer was changed or deployed here.

Protected feature paths (unchanged in this round): `scripts/consumer_contract.py`, `scripts/install.py`, `scripts/mac/install.py`, `scripts/mac/install.sh`, `scripts/mac/test_install.py`, `scripts/test_consumer_install.py`, `scripts/updater.py`, `scripts/updater_checks.py`, `scripts/updater_schedule.py`.

## Contract version 1

```json
{
  "version": 1,
  "consumers": [
    {
      "id": "launcher",
      "name": "dispatch launcher",
      "declaration": ".config/docket/consumer-contract/launcher.json",
      "wait": "Fork",
      "must_learn": "the pickup values and JSON fields used by dispatch"
    },
    {
      "id": "guard-hook",
      "name": "guard hook",
      "declaration": ".config/docket/consumer-contract/guard-hook.json",
      "wait": "Hook",
      "must_learn": "the settings keys reported by docket guard paths --json"
    }
  ],
  "pickup_values": [
    "build_blocked", "build_error", "building", "granted", "held", "in_review", "map",
    "needs_design", "turn_ended", "unclaimed", "waiting_for_slot", "waiting_for_undo", "waiting_on_you"
  ],
  "retired_pickup_values": {},
  "guard_paths_keys": [
    "checkout", "config", "data", "data_root", "git_common", "owner_commands", "owner_flags",
    "owner_ui_send", "projects", "projects_local"
  ],
  "launcher_fields": {
    "ready --go": ["hold", "id", "labels", "pickup", "stale_claim", "status", "title", "why"],
    "capacity": ["granted", "ids", "next", "remaining", "running", "status"],
    "capacity.granted[]": ["expires", "job", "ticket"],
    "slot ask": ["state"]
  }
}
```

# docket-nwi.35 — Consumer contract

Docket publishes contract v1 with `docket contract --json`. The documented Linux and paired Mac installers stop before replacing Docket if a consumer is behind. The operator can explicitly accept a named consumer with `--accept-behind launcher` or `--accept-behind guard-hook`; each accepted mismatch still prints a warning. `docket ready --go` names a behind consumer once per contract version on stderr, without changing stdout or the command's result.

The scheduled updater checks the target checkout before compiling and the staged contract again before activation, including a relaunch of an already staged candidate. It does not have an override and does not run or update either consumer. The selector and running build stay unchanged when a declaration is behind. The local schedule status and stderr name the consumer. The desktop wire format and wording stay unchanged: `waiting_fork` / **Waiting for fork** means the dispatch launcher; `waiting_hook` / **Waiting for hook update** means the guard hook.

## Rollout order

1. **Skills:** verify the launcher understands every v1 pickup (notably `granted`) and the listed JSON fields. Have its installer write `{"version":1}` to `~/.config/docket/consumer-contract/launcher.json`.
2. **Dotfiles:** verify the guard hook understands the full v1 `guard paths` key set (notably `projects` and `projects_local`). Have its installer write `{"version":1}` to `~/.config/docket/consumer-contract/guard-hook.json`. Route the Linux `task docket:install` through `python3 scripts/install.py`, not raw `cargo install`; keep the paired `scripts/mac/install.sh` route on macOS. Both declaration paths are fixed relative to home, independent of `XDG_CONFIG_HOME`.
3. Install both declarations on the publishing desktop before its first v1 Docket install. Port/install those consumers on enrolled machines, and update the local checkout that supplies each enrolled scheduler **before** publishing a v1 desktop receipt. An old `NoopComponents` scheduler can't enforce the new comparison. If a new scheduler waits, update the named consumer and its declaration; the next poll can proceed without an override.
4. Install the new desktop build using the checked installer, relaunch, and publish the verified receipt as usual. Don't publish declarations for untested builds just to clear a wait.

**Follow-up:** once the Foreman runner lands, add a consumer row for `id: foreman`, `name: Foreman runner`, `declaration: .config/docket/consumer-contract/foreman.json`, `wait: Fork`, and a `must_learn` entry naming the Docket fields the runner actually uses. Bump the contract and have the runner's installer declare that version after verification. No Foreman, skills, or dotfiles files changed here.

## Contract version 1 (full CLI output)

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

No pickup was renamed in v1. To retire one, mark it in a release snapshot and keep the old spelling in that version's actual serialized values. The drift test rejects a later removal without an earlier retirement. There is no version-dependent alias machinery.

## Evidence

- Red first: `cargo test -p docket-cli --no-default-features --locked --test contract` found the missing command and the absent first-run warning. Temporary mutations `granted` → `reserved` and `projects_local` → `project_settings_local` independently failed the pickup and guard drift assertions without a version bump; neither mutation was committed.
- `python3 -m unittest discover -s scripts -p 'test_consumer_install.py'`: 5 passed after failing on the original unchecked installers. Covered missing and malformed declarations, refusal before touching the destinations, explicit override, and quiet matching installs.
- `DOCKET_TEST_CLI="$PWD/target/debug/docket" python3 scripts/updater_checks.py ScheduleRollout.test_scheduled_contract_waits_name_the_consumer_and_keep_the_running_build` failed on the original scheduled job, then passed. A v2 fixture target against a v1 launcher and then a missing hook sent real CLI check-ins through a fake transport. The running SHA stayed pinned until both declarations reached v2, then the scheduled job updated with no warning. `ScheduleRollout.test_relaunch_checks_the_declaration_again_after_staging` also passed.
- `python3 -B -m unittest discover -s scripts/mac`: 36 ran, 1 platform skip. No live Mac, launchd, desktop-window, or browser check was run. `docket check` and commit hooks returned valid with unrelated existing ticket warnings. No ticket records changed.

## Review notes

- **Standards:** Reviewed against `55b1b39a69c76835d2183edd9acc6d1a406de80d`. The table is one shipped file (the duplicate is the frozen release test fixture). Kept the updater's existing transition table and moved platform path resolution through existing platform helpers rather than changing the boundary test. Fixed catalog coverage, the fixture's in-checkout warning directory, and standalone Mac imports found by earlier gates. No open findings.
- **Spec:** Confirmed install refusal/override, schedule waits and unchanged wire/UI, matching activation, missing-file behavior, first-run stderr, and pickup/key/field drift coverage. No product UI change. Foreman and consumer upgrades are follow-ups, not silently performed here.
- **Risk:** Running and rollback generations don't face a new install preflight; only a candidate does. The scheduled comparison before compile and again before activation leaves the previous selector intact when either consumer is behind, including after a staged relaunch. Verified with the actual scheduled entry point and check-in CLI under fixtures, not an enrolled machine. Release risk is order: an old scheduler or a raw Cargo install bypasses the comparison, so switch the checkout/task routes before publication. No open code finding from the review.

## Protected paths changed

`scripts/consumer_contract.py`, `scripts/install.py`, `scripts/mac/install.py`, `scripts/mac/install.sh`, `scripts/mac/test_install.py`, `scripts/test_consumer_install.py`, `scripts/updater.py`, `scripts/updater_checks.py`, `scripts/updater_schedule.py`.

## Commits and final gate

`53c77aec`, `bf174c23`, `7f220753`, `110f9786`, `f5239c1f`, `4a98dcb9`. Passing HEAD: `4a98dcb98eb8f0d337eebf0a60730d9acb380a7a`. Worktree clean.

From the main checkout, with the exact gate command list (one command):

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.35 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Final terminal `t64t` exited 0: `check_gate docket-nwi.35: ok` and `gates feat/docket-nwi.35-consumer-contract: ok`. `builds/docket-nwi.35/gates.json` records this exact HEAD and command with exit 0 (local tracking base `29730edbf4c0191cd17c404208c147a63857b16d`). An earlier attempt expired wholly in the slot queue and was retried. Earlier code/test failures were fixed before the final run.

No scratch windows or interactive test sessions started. Finished command terminals: `t5x6`, `t5y0`, `t5y5`, `t5yc`, `t5yg`, `t5yj`, `t5yp`, `t614`, `t62j`, `t62r`, `t63f`, `t63h`, `t64t`.

Initial malformed shell command `hc --skill; (cd ~/dev/utils/docket && docket show docket-nwi.35) NOP` was refused: `BLOCKED: docket-owner.py: Could not verify shell destinations or file path: CalledProcessError: Command '['shfmt', '-ln', 'zsh', '--to-json']' returned non-zero exit status 1.` The malformed invocation was not run; the two read-only commands were issued normally afterward.

# docket-z06 — Script contract v2

## What changed

Script commands given `--json` now write `{"code":"…","message":"…"}` to stdout on command errors. The code comes from the error, not its wording. Docket still prints the legacy stderr diagnostic and uses the same exit status. Commands without `--json` do not gain refusal stdout. Existing result records keep their own formats and exits, including nonzero pull verdicts, design gaps, validation reports and wait timeouts.

`crates/docket-core/src/consumer_contract.json` now lists command paths, flags, positional forms, fields, scalar results and codes. The test snapshot at `crates/docket-core/tests/fixtures/consumer-contract/2.json` pins those promises. The CLI tests also check advertised verbs and flags against the parser and check selected fields against real CLI output. No changes to skills, dotfiles, Foreman, authorization rules or Herdr integration.

## Before declaring version 2

Use a candidate v2 binary in a scratch checkout. Do not replace the installed v1 CLI just to verify the declaration. Keep the older command probes until machines with v1 have updated.

- `~/.config/docket/consumer-contract/launcher.json` (skills): require `docket contract --json` version 2 and verify the command forms, pickup values, and fields Dispatch consumes against the inventory. Run the dispatch tests against the candidate. The sk-xr6.122 takeover test must treat only `no_matching_ask` as an absent finishing ask, even if `message` rewords it. Test that `unknown_command` alone triggers the optional-command fallback; malformed arguments and actual failures must not look like an older CLI. Keep the existing verdict readers for `pull show`, the design commands and `check`. Retest the old stderr fallback against v1. Then write `{"version":2}`. Keep the optional `issue_chat` and absolute `executable` entries only if the existing launcher capability check passes.
- `~/.config/docket/consumer-contract/guard-hook.json` (dotfiles): require version 2 and compare the inventory's `guard_paths_keys` to the keys the hook recognizes. Confirm that the candidate's real `guard paths --json` emits those keys. Test `doc path` and question readback, and run the switched `verify-merge` matrix with the Python, shell and Pi guards. `pull checkout` must still require `reason=tracked`; `pull show` must still enforce its version-1 verdict shape, exact head pin and approved reasons. A JSON refusal or an unreadable response must never authorize a write or merge. Then write `{"version":2}` with no extra keys.

The v1 runtime callers can keep using today's stderr text and exit statuses against v2. I compared the installed v1 CLI to the candidate in a scratch checkout: missing ticket, unknown command, bad arguments and owner-only question answer kept byte-identical stderr and exit 2. `show`, `question ls/show` and `pull checkout/show` kept identical result bytes and exits in that probe. The candidate also matched the exact three-line sk-xr6.122 slot-withdraw diagnostic and exit 2. Install preflight waits for both v2 declarations, and a successful `ready --go` can print the existing behind-consumer reminder for v2. I did not install the candidate or write either declaration.

## Caller migration

On nonzero exit, readers can use `message` for diagnostics and `code` for decisions. `invalid_arguments`, `not_found`, `owner_only`, `not_allowed`, and `docket_failed` are not empty results. Leave existing result records on their current readers. A missing or unknown error code is still a failure unless the tested v1 fallback applies.

| Caller | Docket commands | Migration |
| --- | --- | --- |
| Dispatch `launch.py` | `ls`, `show`, `doc path [--next]`, `ready --go [--scope]`, `stalled [--scope]`, `capacity`, `slot --help`, `slot ask/redeem/launch-failed/release`, `hold`, `release`, `update`, `question ls/show`, `repo rules [--pull]`, `settings rule-copy`, `pull verify-design` | Use `unknown_command` for the rule-copy and optional-command probes. On slot `no_action`, refresh capacity rather than claiming a launch; keep failing on `not_allowed`, `invalid_arguments` and `docket_failed`. Keep checking grant identity and the pin. |
| Dispatch `closeout.py`, including the sk-xr6.122 change | `show`, `ls`, `stalled`, `hold --list`, `hold`, `release`, `update`, `note`, `close`, `check [--all/--clean-closed]`, `doc path`, `repo review-routing`, `repo rules --pull`, `pull checkout/show/verify-design/check-body`, `question ls/new/show`, `step list/create`, `message ls/new`, `slot withdraw` | Withdraw: only `no_matching_ask` replaces the exact English comparison. Body check: only `unknown_command` replaces the old command probe. Do not treat `not_allowed` or `docket_failed` as absent. Keep `check.valid/errors` and the pull/design verdict handling. |
| Dispatch `docket_query.py` | `guard paths` and the optional JSON commands it wraps | Replace the unknown-command stderr prefix check with `unknown_command`, retaining that prefix only for v1. All other failures stay failures. |
| Dispatch `go-state.py`, `recheck.py` | `ready`, `ready --go`, `ls`, `stalled`, `capacity`, `hold --list`, `doc path`, `question ls`, `step list`, `coordinator`, `guard paths`; typed `instruction list` via `instruct.py` | Use `unknown_command` only where the existing legacy path allows it. Do not turn failed reads into an empty queue. |
| Dispatch `ask.py`, `file-design-question.py` | `hold --list`, `step list/create`, `question ls/new/show`, `stalled`, `release` | If using docket's `--one-ask` path, use `ask_conflict` for a different open ask and `docket_failed` when docket could not check. A successful `reused` result is not a refusal. |
| Dispatch `instruct.py` | `ls`, `show`, `doc path`, `note`, `hold --list`, `hold`, `release`, `instruction list/outcome` | Use `unknown_command` in place of the missing-instruction regex. Keep the abandonment readback check; a failed outcome does not release a hold. The other `instruction` lifecycle verbs and model-defaults commands retain their v1 promises. |
| Dispatch `loop_record.py`, `sync-main.py`, `ready-repos.py`, `coordinator-start`, `preview-cleanup.py`, `clear_checks.py` | `loop_record`: `doc path`, `show`, `stage`. `sync-main`: `branch`. `ready-repos`: `ready`. `coordinator-start`: `show`. `preview-cleanup`: `doc path`, `show`. `clear_checks`: `show`. | Use `message` for an explicit JSON failure rather than printing raw stdout. `not_found` identifies a missing ticket, not permission to proceed. An unreadable `branch` is still `docket_failed`. Plain writes may keep checking exit and stderr. |
| Dotfiles `docket-owner.py`, `role_commands.py`, `recorded-asks.py`, `lint-approval.py`, `stalled-go.py`, `merge-approval.py` and shell wrapper; Pi `house-guard/index.ts` | `contract`, `guard paths`, `doc path`, `question ls/show`, `coordinator`, `stalled`, `capacity`, `pull checkout/show`. The role hooks also check literal write commands such as `new --owner-request`, `note`, `update --status/--body`, `hold/release/close`, and `step create`. Pi delegates to the same hooks. | Keep denial on any failed or malformed read. Codes such as `not_found` and `docket_failed` can improve diagnostics, never grant permission. Keep existing approval `reason` values and path inventory checks. |
| Foreman runner `Commands`, `RepoFacts`, `Design`, `Hold`, `Integration`, `Disagreement` | `repo status/review-routing`, `coordinator`, `settings show`, `ready --go`, `capacity`, `ls`, `show`, `branch`, `question ls/show`, `step show`, `hold --list`, `hold`, `release`, `instruction list`, `pull show/sent-back`, `new`. Other build commands go through Dispatch. | Keep treating failures as lack of evidence. Decode the error's `code` and `message` for diagnostics, but keep the special `pull show` nonzero verdict path before generic error handling. Foreman has no separate consumer declaration. Its `No coordinator is running` branch is an existing successful route result, not a CLI refusal; v2 records that value without changing it. |

## Evidence

- RED: `explicit_json_refusals_keep_the_plain_diagnostic_and_exit_status` failed on EOF for `show test-missing --json`. The slot withdrawal test then failed with `invalid_arguments` instead of `no_matching_ask`. The contract test failed with version 1 instead of 2.
- Planted removal: I removed `no_matching_ask` only from the shipped contract. `cargo test -p docket-core --locked --lib changed_contract_requires_a_new_release_snapshot` failed at the release snapshot assertion (exit 101). I restored it. A separate test also checks that dropping a command, a field or a code is rejected. Logs: `/var/tmp/docket-z06-script-contract/{red,slot-red,contract-red,mutation}.log`.
- GREEN: focused CLI, slot, question, step and contract tests, all-target Clippy with denied warnings, and the full workspace passed. The scratch compatibility probe is `/var/tmp/docket-z06-script-contract/compare-v1-v2.py`. `docket check` in the main checkout reported `valid: true`.
- Final recorded HEAD: `6374103a55d50c95e2face71f543ace6a98efa46`. Commits in order: `c76097c1`, `873febf8`, `c967b8fa`, `c256425b`, `a75c5865`, `6374103a`. The worktree is clean.

From `~/dev/utils/docket`, ran:

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-z06 --gate-timeout 7200 \
  --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh' \
  --gate 'python3 -B -m unittest discover -s .agents/skills/verify-merge' \
  --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"'
```

Herdr `t9zn` exited 0 and printed `gates feat/docket-z06-script-contract: ok`. The three commands record exit 0 in `~/dev/utils/docket/builds/docket-z06/gates.json` at that HEAD. Workspace tests took 925 seconds. Gate log: `/var/tmp/docket-z06-script-contract/gate-6374103a.log`. No interactive test agents or windows were started.

## Review notes

Reviewed against the brief's base `02e88714d4faddf3f32f05234f6a55849075099d`.

- **Standards:** Ready. Fixed Clippy findings without suppressions: the error match, parser function length, untyped test JSON and the scratch fixture write. The final lint and formatting gates passed. No state transition table changed.
- **Spec:** Ready. Updated tests that intentionally expected empty stdout on explicit JSON failures, including the branch, ask and stale-design cases. Kept plain diagnostics, original exits and existing result shapes. Added the fallback `ready` and Stop hook fields to the pinned inventory. No product visuals or consumer repo changes were in scope.
- **Risk:** Ready after the planned consumer declarations. The safety check is that a refusal still takes the same exit path and that a structured report cannot become approval. The installed-v1 comparison and all three switched merge guard paths passed. The macOS installer tests use a fixture, not a real macOS install. Cross-repo reader migrations and declarations remain with the coordinator; none were attempted here.

# docket-n0r.13 — Install setting

## Changed

- `docket settings show` and `settings change` support `install=always|risky|never` and `install=template`. Preview and history use the existing settings flow. `never` is looser than `risky`, which is looser than `always`.
- Production, Personal and Prototyping all default to `always`. Decision 12 sets no install default; this preserves the previous behavior for projects with an install command. Version 1 settings documents and rule copies without `install` still read correctly.
- `repo rules` emits `install` between `integrate` and `close-out`. It still uses the factory settings for every stage, as directed. Saving an install override does not change the CLI's rule answer or skip a live install until docket-n0r.10 activates saved settings. The consumer contract does not enumerate stages, so it did not change.
- The window counts saved and unsaved install changes and uses plain preview wording (`Install: Always → Only for risky changes`). Its Install row still says “Written in the project's instructions”; showing the effective setting and adding choices/reset are follow-up work.

## Close-out contract

The reviewed sk-04s.12 consumer calls `docket repo rules <ticket> --json` **without** `--pull` after merge. It reads `answer.stages[]`. The current factory-backed CLI produces:

```json
{"stage":"install","applies":true,"why":{"setting":"install","value":"always","risks":[]}}
```

The core emits this shape for an explicit `never`:

```json
{"stage":"install","applies":false,"why":{"setting":"install","value":"never","risks":[]}}
```

Under `risky` the same shape uses `why.value: "risky"`. It skips only if all applicable checklist risks are decidable and none matches. With the default checklist, the ticket-only call lacks the pull's one-way, named-folder and dependency facts, so it installs and lists those risks as `unreadable`; a checked size with a limit is treated the same way. The existing `--pull` reader still accepts only open pull requests; a supplied merged pull follows its unreadable path, so missing facts cannot be used to skip a risky install. Try it and all other stages keep their previous fact rules. Skills and live installation were not changed or exercised.

## Evidence

- CLI: `install_can_be_turned_off_and_restored_from_history` failed before the new row (`None` instead of `always`) and passed after. `repo_rules_reports_the_factory_install_rule_until_settings_activation` verifies the exact row fields for all three factory types even with a saved `never` override. Focused CLI: 10 settings, 60 receipt and 6 contract tests passed.
- Core: `install_serializes_after_integrate_and_uses_post_merge_risks` failed before the new row (`close-out` followed `integrate`) and now passes for always, never, risky with clear or matching facts, and risky with missing facts. `missing_pull_facts_only_count_for_checked_install_risks` verifies size and ticket-only checklists and unchanged Try it behavior. `preview_splits_by_direction`, `a_docket_update_alone_changes_no_project`, `a_rule_copy_without_install_keeps_installing`, and `a_rule_copy_is_saved_once_from_the_stored_settings` passed. Focused core: 403 tests passed.
- Window: `install_preview_uses_plain_words_without_an_install_control` failed on the raw text `install: always → risky` and passed after the label mapping. Three preview wording tests passed. No browser or desktop preview was needed for this slice; no scratch window or child test agent was started.
- `docket check` in the main checkout: valid, no errors, existing claim/Go warnings only.

## Try it

In a registered scratch project, run `docket settings show --json`, then stage `docket settings change install=risky --owner` and run `docket settings preview --owner`. Expect `install` to start at `always` and move to the looser side. Use `docket settings discard --owner` to leave nothing staged. Nothing was installed or deployed; there is no preview unit, URL or recording.

## Review notes

- **Standards:** No open findings. Reused the existing settings and rules paths rather than creating a new stage workflow. The earlier gates caught a serde helper lint and untyped JSON test macros; both were removed, and the workspace Clippy recheck passed with warnings denied.
- **Spec:** No open findings against the ticket and coordinator clarifications. Saved overrides deliberately remain dormant in `repo rules`; the screen's editable Install row and skills close-out are outside this build.
- **Risk:** Executable tests verify the additive v1 stage row, prior settings documents and rule copies, and conservative handling of missing risks. This is an upgrade guarantee, not a downgrade guarantee: older strict readers can reject new setting overrides and new rule copies containing `install`. No approval or merge-verdict behavior was changed. Live merged-pull fact collection is unchanged and was not verified against a forge.

## Commits and final gate

- `5615f701` Add the project install setting and rules stage
- `c2e10f7a` Use the standard settings wire encoding for install
- `f7531e4d` Check the install rule with typed JSON assertions

Passing HEAD: `f7531e4d326f266b89ef3f3bc5fcc11ba5e7a3d9`. Worktree clean. Recorded from the main checkout:

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.13 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The command list is the single `--gate` above. Terminal `t8nx` exited 0; `~/dev/utils/docket/builds/docket-n0r.13/gates.json` pins the passing HEAD. Final output:

```text
check_gate docket-n0r.13: ok
gates feat/docket-n0r.13-install-setting: ok
```

Receipt timings: fmt 4s, clippy 0s, no-desktop 20s, workspace test 1209s, deny 2s, lint-floor 0s, guard-text 1s, script-tests 31s, mac-tests 0s; total 2229s including slot wait. Earlier gate logs are `~/dev/utils/docket/builds/docket-n0r.13/gate-fail-1.log` and `~/dev/utils/docket/builds/docket-n0r.13/gate-fail-2.log`.

Scratch command terminals (all exited; no interactive test sessions): `t8m7`, `t8mf`, `t8mk`, `t8mw`, `t8n0`, `t8nb`, `t8nf`, `t8ng`, `t8nr`, `t8ns`, `t8nw`, `t8nx`.

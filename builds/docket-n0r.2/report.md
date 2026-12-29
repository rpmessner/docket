# docket-n0r.2 report: change project settings from the command line

Branch `feat/docket-n0r.2-settings-cli`, HEAD `a41e18c6ccbb197986177981241803baede8c2f7` (3 commits on `72d3ad76`). Complete; nothing pushed.

## What changed

- **`docket settings`**: `show`, `history`, `change`, `preview`, `save`, `discard`, `restore`, `rule-copy`. Every command that changes anything except `rule-copy` needs `--owner` and is listed in `owner_commands`, so the guards refuse agents.
- **Core** (`crates/docket-core/src/settings/`): `format` (stored document and template tables), `preview` (stricter/looser), `flow` (the spec's change state table as a `docket_fsm::machine!`), `store` (the only code that touches files).
- **Guard and contract**: `docket guard paths --json` gains `settings`; `settings` added to `guard_paths_keys`.
- No project follows settings. `settings show` says so (`follows_settings: false`), the preview says so (`effects.enforced: false`). No merge verdict, stage, or `rules::answer` input changed. `settings_allowed` not added.
- `rules.rs`: only `Deserialize` derives added to `Template`, `When`, `GoScope`, `DesignPick`, `Risk` (plus `Ord` on `Risk`).
- `project_type::key`: new read of the registry key for a main checkout (settings are keyed by the registry `key`; an unregistered project is refused, as `project-type` does).

## Stored format (version 1)

JSON, pretty-printed, one file per saved version. A reader refuses a `format` other than 1 before looking at other fields, and refuses unknown fields.

```text
$XDG_DATA_HOME/docket/settings/projects/<project>/
  versions/<n>.json   {format:1, number, at, by:"owner", why?, restores?, document}   append-only
  last-good.json      {format:1, number, at, document}   newest copy known readable (written at save)
  draft.json          {format:1, base_version, restores?, document}   unsaved edits
  preview.json        {format:1, base_version, restores?, document, preview}   what a save will write
$XDG_DATA_HOME/docket/rule-copies/<project>/<ticket>.json   {format:1, ticket, project, settings_version, saved_at, source, values, custom_steps?}
$XDG_DATA_HOME/docket/releases/        reserved (release records; later part)
$XDG_CONFIG_HOME/docket/settings-local/  reserved (this machine's exceptions; later part)
```

`document`: `{format:1, project, template, template_version, changed:{...only what differs from the template...}, custom_steps:[{name, point: before_pull_request|after_merge, command, limit_seconds}]}`. `changed` keys: `go`, `design_pick`, `design`, `review`, `visual_skips_review`, `try_it`, `approve`, `checklist:{ticked:[...], size_over?}`. `values` in a rule copy is the resolved set of the same names, so later work can feed `rules::answer` (`Values::settings()` converts to `rules::Settings`).

Templates carry versions: `template_at(template, version)`; version 1 is `Settings::template`. A document resolves against the version it recorded; an unknown version is unreadable, never replaced by the newest. All paths are under `$XDG_DATA_HOME/docket` or `$XDG_CONFIG_HOME/docket`; rule copies never sit in a work folder. Writes are temp file + rename; a new version uses no-clobber, so two saves cannot both win.

## Guard paths and contract

`docket guard paths --json` gains `"settings"`: absolute paths, everything at or under each protected:
`<data>/docket/releases`, `<data>/docket/rule-copies`, `<data>/docket/settings`, `<config>/docket/settings-local`.
`settings` added to `guard_paths_keys` in `consumer_contract.json` **and to the released `tests/fixtures/consumer-contract/1.json` snapshot, version stays 1**: the dotfiles guard (dot-rqr) already accepts `settings` as an optional key at version 1 (`test_settings_key_is_understood`). `contract.rs` test `guard_paths_keys_match_the_versioned_declaration` passes. If the coordinator prefers a version bump, say so.

## How to check, on a scratch project under a temporary HOME

Run with `HOME`, `XDG_DATA_HOME`, `XDG_CONFIG_HOME`, `XDG_RUNTIME_DIR` under a temp folder, a `git init`ed project, `docket init --prefix scr`, and a `projects.toml` with `key = "scratch"` (output is JSON when piped; trimmed here):

```text
$ docket settings show
{"phase":"viewing","saved_version":0,"template":{"name":"production","version":1},..."follows_settings":false}
$ docket settings change approve=risky review=never --owner        -> {"phase":"unsaved"}
$ docket settings change approve=never                              -> error: Only the owner may change a project's settings. Use --owner (exit 2)
$ docket settings preview --owner
{"base_version":0,"stricter":[],"looser":[{"setting":"review","before":"always","after":"never"},{"setting":"approve","before":"always","after":"risky"}],"effects":{"enforced":false,"note":"No project follows these settings yet, ..."}}
$ docket settings save --why "try risky approvals" --owner          -> {"saved":true,"saved_version":1}
$ docket settings change approve=always --owner; docket settings preview --owner
{"base_version":1,"stricter":[{"setting":"approve","before":"risky","after":"always"}],"looser":[]}
$ docket settings save --why "tighten again" --owner                -> {"saved_version":2}
$ docket settings restore 1 --owner
{"restores":1,"base_version":2,"looser":[{"setting":"approve","before":"always","after":"risky"}]}
$ docket settings save --why "go back to the risky version" --owner -> {"saved_version":3}
$ docket settings history
[{"version":1,..."by":"owner","why":"try risky approvals"},{"version":2,..."why":"tighten again"},{"version":3,..."why":"go back to the risky version","restores":1}]
$ docket settings rule-copy scr-1   -> {"saved":true,"source":"saved","settings_version":3,"path":".../data/docket/rule-copies/scratch/scr-1.json"}
$ docket settings rule-copy scr-1   -> {"saved":false,"existing":true,...}
```

Files written: `data/docket/settings/projects/scratch/{last-good.json,versions/1..3.json}`, `data/docket/rule-copies/scratch/scr-1.json`; nothing outside the temp folder. Text output (on a terminal) was also read: `show` lists each setting with `(template: always)` beside a changed one; `preview` prints "Stricter: starts now" / "Looser: only for builds that start later".

## The five checks and their tests

All pass. Core tests are `docket-core settings::tests::*` and `settings::flow::tests::*`; CLI tests are `docket-cli tests/settings.rs`.

1. **Save rules**: `a_save_writes_exactly_what_the_last_preview_showed`, `a_save_after_the_stored_settings_changed_writes_nothing_and_previews_again`, `a_save_that_would_change_nothing_is_refused`, `nothing_saves_or_changes_while_settings_cannot_be_read`; flow: `only_a_preview_state_writes_a_version`, `nothing_saves_while_settings_cannot_be_read`, `edits_end_only_by_discard_or_save`, `a_stale_save_previews_again_and_writes_nothing`; CLI: `a_save_without_a_current_preview_is_refused`, `a_save_after_another_machine_saved_exits_1_with_a_new_preview_and_writes_nothing`.
2. **Stricter/looser split, builds named**: `preview_splits_by_direction` (table: before/after → direction for every setting), `going_back_is_the_opposite_direction`, `a_mixed_checklist_change_names_each_side`, `the_size_limit_matters_only_while_size_is_ticked`, `a_template_switch_is_judged_on_what_it_changes`; running builds named via rule copies in `a_rule_copy_is_saved_once_from_the_stored_settings`.
3. **Not obvious = looser**: `a_custom_step_changed_without_an_obvious_direction_counts_as_looser` (different command, time limit up or down, point).
4. **Unreadable**: `unreadable_settings_give_the_last_good_copy_and_its_age`, `with_no_last_good_copy_everything_needs_approve` (also a newer-format version), `a_rule_copy_of_unreadable_settings_is_the_last_good_copy_or_nothing`; CLI `unreadable_settings_show_the_last_good_copy_and_nothing_saves`.
5. **Docket update changes nothing**: `a_docket_update_alone_changes_no_project` (frozen v1 template table; unknown template version is unreadable), `reading_writes_nothing`, CLI `show_and_history_write_nothing`.

Also: `a_newer_format_is_unreadable`, `a_document_expresses_everything_rules_settings_holds` (every `Settings` field round-trips through stored bytes), `a_document_keeps_only_what_differs_from_its_template`, restore/history (`restore_is_saved_as_a_new_version_and_history_shows_who_when_and_why`, `restore_refuses_unsaved_edits_an_unknown_version_and_the_current_one`), rule copy once/never replaced/under the data folder (`the_rule_copy_is_saved_once_under_the_data_folder_never_in_a_work_folder`), owner-only (`every_command_that_changes_settings_is_owner_only_except_the_rule_copy`), guard paths (`guard_contract_changes_require_review_even_when_a_store_is_empty` now asserts the four `settings` paths and the new owner commands), `names_that_could_leave_the_settings_folders_are_refused`.

## Final gate

```text
$ cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.2 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
gates feat/docket-n0r.2-settings-cli: ok        (HEAD a41e18c6ccbb197986177981241803baede8c2f7)
```

The first gate run failed at HEAD `028751f7` on two unit tests I had not run (`help::tests::every_parser_entry_has_help_examples_and_all_its_flags`: some new commands had one example; `args::tests::catalog_routes_keep_their_jobs`: no route cases for `settings`). Fixed in `a41e18c6`, then the whole core and CLI suites with `--no-fail-fast` and the gate passed. Gate recorded by that same `closeout.py gate` call at the passing HEAD (the brief's repeat-the-gate step is that command).

Gate terminals (both exited): `t845` (`gate-n0r2`), `t84c` (`gate-n0r2b`). Scratch folder under `/var/tmp` removed.

## Review notes

**Standards**: workspace clippy (deny warnings, all targets, all features), fmt, text guard, lint floor and the Python tests pass. The repo's bans (`serde_json::Value`, `Result::ok`, `fs::write`, `unreachable!`, wildcard `map_err`) shaped the code: typed files, `words` module for the one spelling of each choice. State machine skeleton used for the change flow (`flow.rs`); the store derives the state from files and applies the table's effects. Fixed: a save of edits equal to the stored version (found in review) is refused.
**Spec**: decisions 1-5 (template + version, only `changed` stored; defaults for notices etc. deliberately not built), 35 (this machine only), 36 (guard paths, agents refused), 37/39 (preview split, not obvious = looser), 40 (last good copy and age, none → everything needs Approve), 43 (preview first, restore is a new version, history who/when/why), 50 (local-only), save rules and the state table. 38: the rule copy is saved once and never replaced; the stricter-of-copy-and-current merge belongs to the later ticket that makes projects follow settings.
**Risk** (persistence, wire format, concurrency): format carries a version; unknown format/template version is unreadable, never guessed; versions are append-only with no-clobber create, so a racing save loses cleanly and shows a new preview; temp+rename for the rest. Stored `by` is the literal `owner` (agents cannot reach the commands). `rule-copy` is deliberately not owner-only (spec exception): an agent calling it early only copies the current saved rules, and the merge takes the stricter of copy and current, so that cannot loosen anything.

**Not built / open (for the coordinator to file):**
- The preview's "open pull requests" list is always empty and says why (`enforced:false`): the local pull store has no list of open pull requests, and nothing follows settings yet. Builds are named by the rule copies they hold. A later ticket (the one that makes projects follow settings) needs a real source.
- Custom steps are in the format, resolved, and previewed (added = stricter, removed or changed = looser), but have no command to add one yet; nothing in the spec's checks needed it.
- Defaults for all projects (decision 5), checks, notices, releases, local exceptions: only the guarded folders exist.
- Restore while the current settings can't be read is refused (the spec's "Go back to a version" from that screen needs the later window ticket to decide whether to allow it).
- Dispatch must call `docket settings rule-copy <ticket>` at build start; that lives in the skills repo, out of scope here.
- `docket settings` in a project that is not in the registry is refused ("not in your project settings"), the same as `project-type`.
- Unverified: the window; nothing in it touches settings, and the window crate compiled and linted in the gate.

## Try it

Not user-facing (command line only, no visual change). To try: in a registered project's checkout, `docket settings show`, then the sequence above with `--owner`. No preview unit, walkthrough or recording.

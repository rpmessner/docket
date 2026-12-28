# Settings history and recovery (docket-n0r.6)

## What changed

- History replaces the details pane and leaves the steps in place. It shows versions newest first, with local dates, reasons, and the version a restore came from. Owner saves say "You". Preview writes no version. **Save restore** appends one.
- Unreadable settings show the last good version and its age, with Try again and browse-only history. A successful retry keeps edits but requires a fresh preview. With no good copy the window shows no substitute settings, and followed projects require Approve.
- A stale save writes nothing. Edits to different settings survive. When both sides changed one setting, Docket asks which value to keep and shows a new preview. The stricter overlap applies until saving a choice or discarding the draft. A window also cannot save a different preview that another local owner command prepared.
- Preview and apply support a newer shipped template without dropping explicit owner values, even when a new default equals one of those values. **Production 2 in `template-1600` is made-up scratch data. No newer template ships, and no real default changed.** Include that distinction in the PR. The CLI adds owner-only `settings resolve` and `settings template-update`.

Product commit: `7cebfe1d9654873dcb4598edc1714f686975754c`. Follow-ups: `039a6cc0` removes a test import; `1ab7fae3d557f7bd733580251c88e1663df47595` fills in CLI help examples and catalog tests. Neither changes the captured window.

## Evidence

- `cargo test -p docket-core -p docket-window --locked --lib settings`, with the brief's `nice` and job limits: 61 core and 27 native window tests passed. Tests include `history_takes_the_details_pane_and_restore_appends_only_after_save`, `a_read_failure_during_save_keeps_edits_but_requires_a_new_preview`, `an_unreadable_current_version_leaves_only_readable_history_to_browse`, `an_overlapping_save_waits_for_a_choice_then_saves_the_fresh_preview`, `a_missing_newest_version_does_not_revert_to_an_older_version`, `a_save_after_the_stored_settings_changed_writes_nothing_and_previews_again`, `a_window_cannot_save_a_preview_replaced_by_another_owner_command`, `overlapping_stale_edits_cannot_be_saved_without_a_choice`, `a_template_update_waits_for_save_and_keeps_explicit_values`, and `unreadable_settings_follow_the_last_good_copy`.
- Failed first: the History test failed on its empty label; the missing-version test read the older settings instead of the last good copy; the stale test accepted a repeated save without a choice; the template test could not produce a preview. The new focused run passed all four. `docket check` in the main checkout returned `valid: true`, no errors, and unrelated queue/status warnings.
- Native checks ran the built binaries on private 1600×880 light Wayland outputs, reading real scratch files. Restore made version 4 from version 2; stale save and conflict choice wrote nothing, then final confirmation made version 5; the fixture template preview wrote nothing, then Apply made version 4 with template 2 and the explicit Go override intact. Compared recorded versions, not just screen text. Restore and stale-save replay passed again on the final HEAD and the resulting native binary is the **Try it** binary (`t953`). All scratch clients and compositors exited.
- `.agents/skills/verify-merge/verify-merge.py` exited 0 against the local dotfiles and Pi guards (`t94j`, `/var/tmp/n0r6-verify-merge.log`). The 7 followed-project cases, 79 receipt cases, 10,080 linked-model states and 9,072 records-model states had zero mismatches. Python, shell and Pi agreed on the exact `settings_allowed` pin. The verifier used scratch repositories and a simulated forge.
- CLI smoke (`capture.py cli-check`) passed. The first stale save returned a conflict in JSON. `resolve` without `--owner` was refused. The owner choice wrote no version until Save. The shipped catalog refused `template-update` because no newer version exists.
- Capture pairs: `~/dev/utils/docket/builds/docket-n0r.6/evidence/manifest.json`. Before uses cached `origin/main`; after uses the build commit, with only the scratch template catalog patched for the template frame. Same light theme, viewport, and seeded settings per pair. Crop bounds match the approved images.

Captured: d02f13f66a3dc0b55b537eb8b63d813c083ed621 7cebfe1d9654873dcb4598edc1714f686975754c

### Differences from the approved mockups

| Frame | Before, versus approved before | After, versus approved A |
| --- | --- | --- |
| `history-1600` | The real old list prints raw ISO timestamps and `owner`, instead of the prototype's formatted dates and “You”. | Pixel-identical. |
| `empty-1600` | Pixel-identical. | The header omits “Saved here…” because no version exists. The pane and selected History control are unchanged. |
| `restore-1600` | Same raw date/owner difference as History. | The callout says no saved versions are removed, rather than naming just v2 and v3. The effect note explains the real merge rule instead of giving invented build/PR counts. The reason field is the live, taller rounded editor, with a caret. |
| `unreadable-1600` | The old app shows the actual JSON parse error, “Nothing changed”, no saved badge and no changed badge on Go; the mock seeded the old pane's header and generic error. | Same warning, age, read-only values and recovery actions. The left list uses the live step spacing and is shorter. |
| `no-copy-1600` | Same old-header, Go badge and parse-error differences as `unreadable-1600`. | “No readable settings” replaces “Settings unavailable”; the header does not claim anything was saved. No placeholder pane or extra recovery action. |
| `stale-1600` | Real flow leaves Approve selected, shows the unsaved choice in the left list, and uses the old store's status note and live, unfocused editor rather than the mock field and fake counts. | Approve stays selected and displays Always, the saved value. Notice/bar wording works for more than one setting, and the effective value reads “uses Always”. The conditional heading has a slightly larger gap above its card; the real merge-policy note and taller unfocused editor replace the mock content. Save is disabled. |
| `template-1600` | Pixel-identical. | The real merge-policy note replaces fake counts. The live reason editor is taller and rounded and shows the caret. Affected project, owner override, inherited Try it change and Apply are in the approved places. |

## Try it

Native preview only. There is no devserve unit, URL or database; the brief lists no browser checks. Browser walkthrough JSON, recording command and video are not applicable. The native harness seeds the isolated filesystem under `/var/tmp/docket-n0r.6-settings-history/xdg-data`, using made-up `copper-ledger` data rather than a real project. To open a scratch instance on your desktop:

```sh
script=/var/tmp/docket-n0r.6-settings-history/capture.py
bin=/var/tmp/docket-n0r.6-settings-history/docket-native
python3 "$script" try "$bin" history
```

Open **Projects → copper-ledger → Settings → History → Preview restore → Save restore**. Reopen History and look for **Version 4 · Current** with **Restored version 2**. Close the scratch window before running the command again with `unreadable` or `no-copy` in place of `history`. For the made-up template case, use `python3 "$script" try /var/tmp/docket-n0r.6-settings-history/docket-template-fixture template` and click **Preview template update**. Try it manually only on a Wayland desktop; native capture and exercise results above were on the private headless output.

Native replay commands:

```sh
python3 "$script" exercise "$bin" restore stale
python3 "$script" exercise /var/tmp/docket-n0r.6-settings-history/docket-template-fixture template
```

## Review notes

- **Standards.** Reviewed against `d02f13f6`. Added a separate conflict state to the existing screen machine so Save is refused by the same table that accepts Resolve. Removed lint warnings and used the repository's real-store/simulated-input seams. No open Important or Critical standards findings.
- **Spec.** Option A, restore append, both read failures, saved reason/provenance, stale overlap, disjoint-edit retention and template inheritance checked. No real project switches, no cross-machine sync work, and no new template policy. The regular settings picker and template values are unchanged.
- **Risk.** Newest version removal used to fall through to an older entry; now it uses the last good copy if the cache identifies the missing version. The per-project lock and preview snapshot bind Save to the exact base document and draft that were shown; stale saves and choice actions write no version. This was checked through store tests and the actual window. Saved version format is unchanged; new draft/preview fields have defaults for old files; CLI preview fields are optional additions. The fallback and interim strictness feed the existing Go and merge policy rather than a separate window calculation. If the newest entry and all independent evidence that it existed are both physically deleted, the remaining append log cannot detect that loss. A damaged cache after a successful version append is still a two-file durability boundary, not a filesystem transaction. Cross-machine synchronization is out of scope. When integrating sibling settings changes, carry new persisted settings into the three-way comparison in `crates/docket-core/src/settings/rebase.rs`.
- **UX.** Hierarchy, alignment, density, palette and CTA order match Option A. Proximity keeps the reason and Restore action with the version they describe; conflict choices are above their conditional preview and disable Save with explanatory text, not just a colour change. Error recovery gives direct Try again/History paths without edit buttons. The live reason editor is taller than the mock; the left read-only list is slightly denser. No new issue requiring design review in the 1600-light captures. Dark theme, full contrast certification, and accessible keyboard navigation of very long histories were not verified. No separate brand lens.
- **Scratch terminals.** Focused checks/builds `t8p7`, `t8pr`, `t8qb`, `t8qk`, `t8r6`, `t8rf`, `t8rr`, `t8sj`, `t8t2`, `t8t9`, `t8tp`, `t8v5`, `t8v7`, `t8vf`, `t8zh`, `t934`, `t94j`; native/fixture checks `t8s3`, `t8sf`, `t8sm`, `t8t1`, `t8t3`, `t8t8`, `t8td`, `t8vk`, `t8vm`, `t8vr`, `t8vx`, `t8w2`, `t953`. All exited; no child agents were launched. The base and fixture source copies were removed after capture; the fixture binary is kept for Try it.

## Final gate

Recorded command (gate list, in order): `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`.

Started from `~/dev/utils/docket` as `timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.6 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.

First run (`t8vs`) spent 2,177 seconds in the queue, then stopped in Clippy on a redundant test-only `Write` import. Strict Clippy across all workspace targets and features, format checking, and the affected native test passed after removal (`t8zh`).

The retry (`t8zj`) passed format and Clippy, then stalled for over 25 minutes with the same two `sccache` clients and no compiler. With coordinator approval I terminated only the gate's recorded timeout PID (exit 143), confirmed its children exited, and left the shared daemon alone.

With `RUSTC_WRAPPER=` in the launcher environment, `t931` completed the no-desktop build in 23 seconds and reached tests. The CLI catalog checks caught missing help examples and parser-route coverage for the two new commands. Both are now covered; the CLI binary suite (67), guard tests (2) and settings integration tests (9) passed on rerun. The expanded owner-only settings check also passed.

**Passed:** `t935` exited 0 on `1ab7fae3d557f7bd733580251c88e1663df47595`. The same command ran with `RUSTC_WRAPPER=` in the launch environment. `~/dev/utils/docket/builds/docket-n0r.6/gates.json` records the exact command, passing HEAD and step times. The receipt's tracking ref was `a64b0a6d3b26fa2214f522d7d9f86f391ae145d5`; the visual comparison still uses the brief's original base. The checkout is clean.

```text
check_gate docket-n0r.6: ok
gates feat/docket-n0r.6-settings-history: ok
fmt 3s · clippy 0s · no-desktop 2s · test 728s · deny 1s
lint-floor 0s · guard-text 3s · script-tests 27s · mac-tests 1s
```

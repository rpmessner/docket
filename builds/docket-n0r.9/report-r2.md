# docket-n0r.9: sync project settings

Branch `feat/docket-n0r.9-settings-sync`. Review base `ba5498a30834db773d2bd0acc1049355d15c9e12`. Commits:

- `449906d28b6b1392a80eea06d914e6e4ba78ca95` adds the Git store, sync state table, machine exceptions, and merge-time fetch.
- `9f4ff7a4ab8d4c77ce7e0005b1454dc72fd54e86` adds the CLI and settings-screen controls.
- `68b08d5d4508127b0d775258eb0d0c18576f5d98` updates the exact owner-command inventory test.
- `27191759edef292d95970d2f300a2a5ae7a94f87` keeps the settings controls reachable in short windows.

## What changed

A save keeps its local version whether or not Git is reachable. Docket syncs on save or reopening the settings screen, and the owner can retry in the banner or CLI. Concurrent saves to different settings combine. For the same setting, the stricter value applies and a question remains open until the owner chooses. Keep answers that question only. Projects registered only in `projects.local.toml` never publish settings. Machine exceptions have their own CLI preview and save, apply on this machine only, and never go into Git.

A followed-project verdict fetches settings once on its path without Approve. If fetching fails it uses the last good copy, with its age available in `settings sync-status`. Without a good copy it asks for Approve. An exact owner approval still bypasses the settings fetch. No real project was switched over.

## Evidence

| Check | Tests or observation |
| --- | --- |
| Two machines and the owner choice | `another_machine_receives_a_saved_setting`, `concurrent_saves_to_different_settings_reach_both_machines`, `a_concurrent_change_cannot_replace_the_stricter_value`, `an_approve_disagreement_keeps_nevers_unconditional_protections` |
| Network loss and recovery | `offline_save_is_still_saved_and_reaches_the_other_machine_on_retry`, `merge_without_approve_fetches_stricter_settings_then_uses_the_last_good_copy_offline` |
| Concurrent publishers, exceptions, and local projects | `racing_fast_forward_pushes_leave_both_changes_recoverable`, `machine_exceptions_change_the_rules_without_leaving_this_machine`, `only_shared_registry_keys_can_send_settings`, `local_project_never_gets_a_remote_branch` |
| State table and owner boundary | `only_an_open_question_can_record_a_choice`, `retries_and_refusals_never_answer_questions`, `every_command_that_changes_settings_is_owner_only_except_the_rule_copy`, `catalog_routes_keep_their_jobs` |

The first cross-machine test failed with `NoRepository` instead of `Synced` before transport was added. The concurrency tests then failed with `Never` instead of `Risky` or `Always` before reconciliation. The final focused core run passed 69 tests. `guard_probe.py` used the real candidate inventory with the Claude, Pi, and AgY adapters: nine rejected operations and two allowed controls in each. The local Git directory, connection file, and exceptions are beneath the existing guarded `$XDG_DATA_HOME/docket/settings` path. `docket contract --json` is byte-identical to the review base; the new owner commands are in `docket guard paths --json` and the CLI catalog.

In private headless Sway, Keep for Approve left only Review open. Try again sent an offline save to the second machine after I brought the scratch bare repository back. At 520 px, clicking Every ticket changed the draft while the first example and Preview and save stayed visible. The capture terminal was `t91m`. No scratch window remains open.

## Captures

Captured: d02f13f66a3dc0b55b537eb8b63d813c083ed621 27191759edef292d95970d2f300a2a5ae7a94f87

[Manifest](evidence/manifest.json). Before uses cached `origin/main`; after uses the commits above. Both show the same made-up project and effective settings per pair. The before fixtures omit only the sync metadata that their older reader cannot decode. The captures are 1600×640 light and 800×640 dark.

I compared the five approved PNGs pinned at `f65480681af3d546457f800ff9c89ae24e570103`. Every capture uses the shipped Docket layout: Back instead of Board, a read-only template summary instead of the select and changed-count pill, grouped steps instead of the numbered flow, native radio rows, and the existing keyboard strip and footer. The sample project is `music-app`; the mockup's remote tab, extra projects, custom build step, counts, and pretend running work are not seeded. The native window shows its Pairing control. The light theme mutes warning washes, and the badge and banner text use the native ink rather than the mockup's heavier or colored captions.

| Picked change | Differences from option A |
| --- | --- |
| `synced-1600` | Green dot and Synced sit beside History, with no banner. The native Approve radio rows replace the mockup select, and the wider native pane stops before the right edge. |
| `here-only-1600` | The banner refers to the private repository setup step in text. There is no Set up the repository button. The native cards sit below the banner and the footer remains visible. |
| `disagree-1600` | The real labels are `studio` and `laptop`; the row heading is Approve rather than Approve before merging. Rows have a divider and say Applies now instead of Using. The larger native Keep buttons and radio rows leave less of the risk checklist above the fold. |
| `here-only-800` | The offline line says to retry when back online and keeps Try again. The native layout shows the selected Approve pane and an All steps button instead of squeezing the steps beside it. The coordinator line stays hidden at this width. |
| `disagree-800` | Same label and copy differences as at 1600. Both pairs of Keep buttons fit in the banner. The Approve pane uses the released single-column layout, and the checklist sits below the fold. |

The extra `after-r2-sync-failed-1600.png` has no mockup. It shows the approved Saved here only treatment with neutral failure wording and Try again. The critique found no blocked task in the captured states: the single banner groups the question and its actions (common region), and the status text is readable without the colored dot. The 800 dispute makes the settings pane denser vertically than the mockup. The banner keeps the owner decision above the fold and leaves the settings pane scrollable rather than shrinking its type. No brand review or forced-color platform check was in scope.

## Try it

Native window; no browser preview, walkthrough JSON, or video. Run `python3 /var/tmp/docket-n0r.9-settings-sync/capture.py --seed-only disagree-1600` in a desktop terminal. Run the window command it prints. It uses an isolated data directory and a local bare repository, not your live settings. Open Projects, click the gear on `music-app`, and look beside History. Click Keep for Approve. Review should still need a decision. Seed `here-only-1600` instead to see the setup instruction without a configured repository.

## Owner step: connect the private repository

Create an **empty private Git repository** with a name of your choice. On each machine, open a checkout of a shared project and run the commands below. Replace the URL with that repository's SSH URL. Use a different display label on each machine, and the same repository URL on every machine.

```sh
docket settings connect 'ssh://git@HOST/OWNER/REPOSITORY.git' 'studio' --owner
docket settings sync --owner
```

With Git authentication set up, History's neighbor should say Synced or show settings to decide. Do not use a public repository. This build did not create or test a hosted repository.

## Review notes

- Standards. The sync machine declares the states and effects; Git, version persistence, and the window run the effects outside the table. Review replaced an untyped merge representation with typed values and moved Unix directory and null-device details into `docket-platform`. No lint exceptions were added.
- Spec. The capture and input checks use option A. Owner setup stays outside the screen, and exceptions are CLI-only. Reopening the window or clicking Try again retries sync; there is no background service while Docket is closed. The merge check leaves the existing verdict JSON intact.
- Risk. A push compares against the exact fetched parent. Incoming data is validated before it can become current, and a local save survives a rejected push. The racing-push and offline tests ran through real bare repositories. The receipt and guard probes verify the existing owner boundary without changing the contract. Resolving an open dispute does not accept unrelated edits. The check cannot make a remote settings fetch atomic with a later forge merge. No cross-machine credential setup was tested. An older Docket cannot decode the new checkpoint field in local version files. The sync field list covers the settings at this base; extend it when a sibling adds a stored setting.

## Final gate

The first gate (`t8st`) stopped because the exact guard inventory test omitted the four new commands. The test-only commit updates the inventory. The second gate (`t8x3`) caught `the_first_example_stays_visible_in_a_short_window`. At 520 px the new banner left the first option's click target below the clipped step pane. Short windows now use tighter spacing and a scrollable step pane. All 10 settings input tests passed without changing the original regression test.

The final gate (`t91k`) exited 0 at `27191759edef292d95970d2f300a2a5ae7a94f87`. Exact command, run from the main checkout:

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.9 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Recorded gate list: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. Output: `gates feat/docket-n0r.9-settings-sync: ok`. The receipt is [gates.json](gates.json). It records fmt, Clippy, no-desktop, workspace tests (556s), cargo-deny, lint floor, text guard, script tests, and the platform-gated mac check. `docket check` in the main checkout also returned valid with no errors.

The receipt's local tracking ref was `a64b0a6d3b26fa2214f522d7d9f86f391ae145d5` by the time the gate ran. The branch still uses the dispatched review base and the captures name the cached `origin/main` they actually used. This build did not fetch, merge, or push any Docket project branch.

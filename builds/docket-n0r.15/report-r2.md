# Model defaults build

Docket implementation, native checks, and the final gate passed. The installed `dot-95t` guard passed the scratch probe. New sessions will use the defaults after the linked skills change.

## What changed

- **Projects → This machine → Model defaults** opens one page for Builds, Coordinators, and Chats. There are no project overrides. The entry uses the existing Projects menu on `9fc4a0af`; it does not import the unmerged `docket-n0r.5` menu.
- The page previews the next model when a saved choice is limited or missing. It keeps unsaved edits after a write failure. Retry saves the entire set, and Discard restores the previous set. A stale editor cannot overwrite a different saved set.
- `docket model-defaults show|set` uses the same store and resolver as the page. The default build is GPT-6.2 Sol in Pi. Coordinators start from Claude Opus 5.5 in Claude Code. Automatic chats use Opus for owner chats and Sonnet for issue chats. Only Claude Code appears as an explicit choice for coordinators and chats.

- `a1112d5efae0af122fac26f009292de16048c7f9`: core and CLI.
- `a4eae52661406d8ab4fed4b1483075d8d654aa89`: window.
- `88922f61604f4cd63949871e8d44fba401ef2fd8`: CLI catalog checks and platform boundaries.
- `269fce3d9d677569137d7d0a90beff0610ee0b59`: pin the new owner-only command in the guard inventory test.

## Evidence

Captured: 9fc4a0af8f82f4fdcea17a57fa65196d1c448f19 269fce3d9d677569137d7d0a90beff0610ee0b59

The after binary was built at `88922f61`. The only later diff is the one-line guard inventory test expectation in `269fce3d`. The product sources in the captures match the final HEAD.

The 16 PNGs and `manifest.json` are in `~/dev/utils/docket/builds/docket-n0r.15/evidence/`. I built the cached `origin/main` in a separate scratch directory, then removed that copy. Both binaries ran under private headless Sway with the same fixture projects, themes, and sizes. The afters came from driving the real window, not from the prototype. For the failed states, I made the scratch settings directory read-only, confirmed there was no write, restored permissions, clicked Retry, and read the new record. The replay used arrow keys and Enter to choose Sonnet, and verified that Escape during an edit left the draft intact.

I compared the captured RGB pixels to the exact PNGs at `f67f2906ef16cfc5426a6acec4f284798143fd9c`. All before crops differ only in the angle of the Board's animated Building indicator. The before differences are 59–62 pixels at 1600 and 21–22 pixels at 800.

| Change | Differences in the after |
| --- | --- |
| `entry-1600` | Same button, row height, and top position. The existing 560 px menu is 120 px wider than the 440 px future menu in the mockup. The left edge, This machine label, filter, and selected All projects row extend 120 px farther left. Existing 40 px project rows have no summaries and show reorder arrows, type, Park, and Pin, not the mocked hover tools. The existing menu has one shortcut line and ends 64 px higher. The shadow and the exposed Review desk differ accordingly. The Board's animated indicator also differs. |
| `everyday-1600` | Pixel-identical. |
| `failed-1600` | Pixel-identical. |
| `limited-1600` | Pixel-identical. |
| `missing-1600` | Pixel-identical. |
| `everyday-800` | Pixel-identical. |
| `failed-800` | Pixel-identical. |
| `limited-800` | Pixel-identical. |

The destination has one visible primary action and three aligned selectors. The warning sits 8 px below its selector, inside its row (law of proximity). Its wording, not its color, distinguishes a limit from a missing model. Retry and Discard fit side by side at 800 px. The page uses the same type and palette as the mockup and window. Minor affordance: the visible window bar does not navigate while the page is open; use Back. The picker scrolls when more models are installed than fit. Forced-color and screen-reader behavior were not checked.

Preflight passed: workspace Clippy with warnings denied, 411 core unit tests, 66 CLI unit tests, four CLI integration tests, and the platform and text guards. `docket check` passed in `~/dev/utils/docket`; the warnings concerned unrelated tickets. The first CLI test was red because the binary returned `unknown command 'model-defaults'`, then passed against the real command.

- Store and catalog: `a_limited_build_skips_unlisted_models_in_dispatch_order`, `a_missing_choice_prefers_the_starting_model_without_overwriting_it`, `automatic_chat_uses_the_default_for_each_chat_kind`, `chat_and_coordinator_choices_never_offer_build_only_harnesses`, `no_eligible_fallback_does_not_offer_a_build_harness_for_chats`, `saving_a_different_row_keeps_an_unlisted_saved_choice`, `stale_editor_cannot_clobber_another_editor`.
- Editor: `the_editor_applies_a_listed_choice_to_the_draft_only`, `failed_save_keeps_edits_and_allows_one_retry`, `discard_is_the_way_back_from_a_failed_save_without_writing`, `the_saved_record_only_changes_after_an_in_flight_save_succeeds`.
- CLI: `shows_factory_choices_without_a_repository_or_saved_record`, `owner_set_persists_for_both_kinds_of_new_chat`, `agent_set_is_refused_without_writing_any_settings`, `an_ineligible_role_refuses_the_entire_set`.

## What skills must read

Read `docket model-defaults show --json`. The v1 response has `saved.builds`, `saved.coordinators`, `saved.chats`, and `next`. Use the canonical model ID at:

| Launch path | Field |
| --- | --- |
| Ordinary unpinned build | `next.builds.model.id` |
| New project or global coordinator | `next.coordinators.model.id` |
| New owner chat | `next.owner_chat.model.id` |
| New issue chat | `next.issue_chat.model.id` |

`next.*.status` is `available`, `limited`, or `missing`. `next.*.model` is `null` when no permitted fallback can start. Keep the existing wait or refusal in that case. Re-read just before launch. Preserve explicit pins, complex or stuck-review policy, and the current behavior for running sessions. Do not read the saved ID as the launch ID. The JSON command shares the same resolver as the window and accounts for the existing dispatch `limited.json` and factory build fallback order. Store path: `<docket data>/settings/model-defaults/choices.json`. Use the command, not the file, as the consumer interface. I did not start paid sessions to test the linked change.

## Guard command shapes for dot-95t

The machine-wide guard must match `model-defaults set` with either standalone `--owner` or its supported deprecated owner-name alias. Flags may precede or follow the assignments after `set`. The shared parser permits `--json` before the group, between command words, or among the arguments before `--`. The write target does not depend on the checkout. Apply the existing scratch-checkout requirement **and** require a literal, existing, isolated absolute `XDG_DATA_HOME` on the same command.

| Exact shape | Observed or expected verdict |
| --- | --- |
| `docket model-defaults show --json` | Read allowed by the installed guard without isolation. |
| `docket model-defaults set chats=automatic` | Docket exits 2 without a write. |
| `docket model-defaults set chats=automatic --owner` | Before `dot-95t`, the guard refused in a configured project but allowed the invocation from an unrelated checkout. The installed update now refuses in both. No write was attempted. |
| `docket --json model-defaults set --<owner-alias> chats=automatic` | The installed update refuses this alias and argument order in both checkouts too. |
| `env XDG_DATA_HOME=/literal/existing/scratch docket model-defaults set chats=automatic --owner --json` | The updated guard allows this in the unrelated scratch checkout. Docket exited 0 with these arguments and isolated data. |
| `env XDG_DATA_HOME=/literal/existing/scratch docket --json model-defaults set --<owner-alias> chats=automatic` | The updated guard allows the alias with isolated data. Docket exited 0 with these arguments and isolated data. |
| `docket model-defaults set --owner=true chats=automatic` or `docket model-defaults set --<owner-alias>=true chats=automatic` | Docket exits 2. The flags do not take values. |
| `docket model-defaults set chats=claude:claude-sonnet-5-5 coordinators=openai-codex/gpt-6.2-sol --owner` | Docket rejects the entire batch in scratch data because Pi is not eligible for Coordinators. |

The installed guard also refused a direct write to the isolated protected record. Guard probe and verdicts before and after the update: `/var/tmp/docket-n0r.15-model-build/verify_guard.py`, `guard-verdicts.log`, and `guard-verdicts-final.log` in the same folder.

The shell refused the literal reply before `hc` ran. Refusal: `BLOCKED: Owner action or unclear target: ask the owner through a docket question.` The exact rejected command was:

```sh
hc send t805 '[docket-n0r.15 guard shapes] CLI tests: `docket model-defaults set chats=automatic` is refused by Docket (no owner flag); `docket model-defaults set chats=claude:claude-sonnet-5-5 --owner --json` succeeds as owner against scratch data; `docket model-defaults set chats=claude:claude-sonnet-5-5 coordinators=openai-codex/gpt-6.2-sol --owner` is refused atomically for an ineligible role. Guard must catch `docket model-defaults set chats=automatic --owner` and the identical `--<owner-alias>` deprecated alias, including owner flag before assignments, and optional `--json` before or between command words or anywhere before `--`. Guard should let `env XDG_DATA_HOME=/literal/existing/scratch docket model-defaults set chats=automatic --owner` through in an otherwise eligible scratch checkout. `--owner=...` and `--<owner-alias>=...` are not accepted by Docket. Reads: `docket model-defaults show --json` needs no isolation.'
```

## Try it

This is a native GPUI app. There is no preview unit, HTTP URL, browser walkthrough JSON, or database. To open an isolated native preview on your display, run:

```sh
python3 /var/tmp/docket-n0r.15-model-build/preview.py --case everyday
```

The script seeds disposable projects and settings under the temporary directory it prints. Open **Projects → Model defaults**, change Chats to **Claude Sonnet 5.5**, and click **Save changes**. Expect **Model defaults saved.** Go Back and reopen Model defaults. Chats should still show Sonnet. Close the window to remove the preview data. Use `--case limited --theme dark` or `--case missing` to see a fallback without changing your own settings. The fixture model entries do not launch agents.

Native replay and recording command:

```sh
python3 /var/tmp/docket-n0r.15-model-build/capture.py after /var/tmp/docket-n0r.15-model-build/docket ~/dev/utils/docket/builds/docket-n0r.15/evidence --video ~/dev/utils/docket/builds/docket-n0r.15/evidence/model-defaults-native-800.webm
```

Replay exited 0. The video is an 11.3-second VP9 recording at 800×670: `~/dev/utils/docket/builds/docket-n0r.15/evidence/model-defaults-native-800.webm`. No scratch window remains open. No child Pi sessions were started.

## Review notes

- **Standards.** The save lifecycle uses `docket_fsm::machine!`; disk writes run outside the transition. Tests cover retry, discard, refusal of duplicate saves, and randomized edit and save sequences. The first gate found incomplete CLI help examples and route coverage. Fixed both, plus an OS-boundary finding in preflight. Workspace Clippy and the platform and text guards passed afterward. The second gate caught the missing expected owner command in the guard inventory snapshot. Added that entry, without changing the guard or weakening the snapshot. No remaining Critical or Important findings.
- **Spec.** All eight pictured states were exercised against the native window. The entry reflects the menu on the assigned base, as required. Live startup behavior is outside this Docket build and needs the linked skills verification. No other open findings.
- **Risk.** Atomic whole-record writes and stale-writer refusal both ran through the store; the native read-only test also preserved the draft and later saved it. The old guard check relied on the checkout, which does not select the machine-wide store. The installed `dot-95t` update refused both flag forms without isolated data and allowed both with it. Dotfiles and skills launchers were not changed here.

## Final gate

The first run (`t8cg`) exited 1 after `catalog_routes_keep_their_jobs` and `every_parser_entry_has_help_examples_and_all_its_flags` failed. Its full output is `~/dev/utils/docket/builds/docket-n0r.15/gate-fail-1.log`. Both tests, and the additional platform-boundary preflight, passed after `88922f61`.

The second run (`t8f6`) exited 1 because the guard inventory test had not yet pinned `model-defaults set`. Its output is `~/dev/utils/docket/builds/docket-n0r.15/gate-fail-2.log`. The guard, contract, settings, and model default integration tests passed together after `269fce3d`.

The third run (`t8fk`) exited 0 at `269fce3d9d677569137d7d0a90beff0610ee0b59`. The command was:

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.15 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Output: `check_gate docket-n0r.15: ok`, `gate: slot 1 of 3 after 0s wait`, and `gates feat/docket-n0r.15-model-defaults: ok`. `~/dev/utils/docket/builds/docket-n0r.15/gates.json` records exit 0 for format, Clippy, no-desktop, workspace tests, cargo-deny, lint floor, text guard, script tests, and the Python tests under `scripts/mac`. The gate took 621 seconds; workspace tests took 584. The gate recorder used local tracking tip `635258113f0be282b353789b0ae962706a6f3990` as its base. The before captures use the brief's original pinned base. The gate log is `/var/tmp/docket-n0r.15-model-build/final-gate-r3.log`.

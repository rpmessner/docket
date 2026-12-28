# docket-n0r.9: settings history and sync together

Local merge `853f6ba1f1a4b2c1f18a69f84ef2b59f7b480557` joins the previous branch tip `c343238be09185c380baf4baf14f1ae24fa88cf4` and main `02e88714d4faddf3f32f05234f6a55849075099d`. No fetch, push, or PR merge.

History and restore stay available alongside the sync badge and banners. A window save still writes only the preview it showed; it hands a successful local write to background sync. If an incoming save made the preview stale, the window shows the new preview and leaves publication alone. Both owner-only `settings resolve` forms remain available: `SETTING mine|elsewhere` for a draft overlap and `VERSION SETTING first|second` for a sync disagreement. Merge-time rule reads still fetch once and fall back to the last good copy, while also respecting stricter rules for overlapping drafts.

## Captures

Captured: 02e88714d4faddf3f32f05234f6a55849075099d 853f6ba1f1a4b2c1f18a69f84ef2b59f7b480557

[Manifest](evidence/manifest.json): five matched before/after pairs and the neutral failure extra. All 11 PNGs were recaptured from the two fresh native builds at 1600×640 or 800×640. Each is byte-identical to its round 4 counterpart. The approved option A PNGs are pinned at `f65480681af3d546457f800ff9c89ae24e570103`.

| Capture | Comparison to the picked picture |
| --- | --- |
| `synced-1600` | Bold Synced and green dot beside History, no banner. Approve uses native radio rows, not the mockup's select. |
| `here-only-1600` | Amber banner and dot, bold title and badge, and Set up the repository at right. The button opens instructions with copy actions. Native controls are taller than the mockup's. |
| `disagree-1600` | Orange title and banner; bold count next to History. Both values and Keep choices are shown. Native says Applies now instead of Using and Approve instead of Approve before merging. The native controls leave less checklist above the fold. |
| `here-only-800` | Dark amber banner and Try again at right, with offline retry copy. Native uses one Approve pane and All steps rather than the mockup's two columns. |
| `disagree-800` | Dark orange title and banner; the count and both pairs of Keep buttons fit. Native uses a single pane and All steps; the full checklist scrolls below. |

The native views retain the shipped Back, template summary, grouped steps, chrome, and footer. The fixture uses `music-app`, `studio`, and `laptop`, not the mockup's other projects, custom step, or running builds. The neutral failure capture uses the amber design and has no mockup equivalent.

## Review notes

- **Standards:** Resolved ten conflicted files and removed the duplicate `settings resolve` catalog entry while preserving both argument forms. Warnings-denied workspace Clippy and `git diff --check` passed. Focused checks passed: 87 core settings tests, 31 window settings tests, and 19 CLI contract, guard, and settings tests.
- **Spec:** `history_takes_the_details_pane_and_restore_appends_only_after_save`, `an_overlapping_save_waits_for_a_choice_then_saves_the_fresh_preview`, and `repository_setup_copies_commands_and_escape_returns_to_settings` passed. In the native fixture, History displayed saved versions while both questions stayed visible. Returning to Settings and clicking Keep resolved only Approve. In the offline fixture, Try again sent the saved change to laptop. The owner-only guard tests exercised both resolve forms.
- **Risk:** The save path holds the sync lock before the edit lock; publication begins only after both are released. `a_fetched_save_rebases_the_shown_preview_before_it_can_publish` verifies the stricter rule is in force after fetching, a stale preview writes nothing, and the exact resolved preview remains local until sync. Machine exceptions do not count as newer saved edits when checking overlap. Install remains covered by the two-machine regression. No repository format changes or hosted repository tests in this round.

## Try it

Native window, not a browser preview. Run `python3 /var/tmp/docket-n0r.9-settings-sync/capture.py --seed-only disagree-1600`, then run the native-window command it prints. In Projects, open the gear for `music-app`, then click **History**. Saved versions should appear while the two sync questions stay above them. Go back to Settings and choose one Keep button; the other question should stay open. The fixture uses a scratch project and local bare repository.

### Owner step

Create one empty **private** Git repository. From a shared project's checkout on each machine, run the commands below with the same SSH URL and a different machine label:

```sh
docket settings connect '<ssh url>' '<label>' --owner
docket settings sync --owner
```

Before connecting, **Set up the repository** opens instructions and copies these commands without running them. After connecting, the screen should say Synced or show settings to decide.

## Final gate

Terminal `t9vr` exited 0: `gates feat/docket-n0r.9-settings-sync: ok`. The [receipt](gates.json) pins main `02e88714d4faddf3f32f05234f6a55849075099d` and passing HEAD `853f6ba1f1a4b2c1f18a69f84ef2b59f7b480557`. Workspace tests took 702 seconds; cargo-deny and the remaining guards passed. Main-checkout `docket check` returned valid with no errors. The worktree is clean; capture terminals exited, no scratch window remains, and the temporary baseline source and build were removed.

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.9 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

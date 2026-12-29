# docket-n0r.9: match the picked sync design

Commit `26950ab0d37dd6d52534cd7c80ef83846c8e8f20` on `feat/docket-n0r.9-settings-sync`. Review base `ba5498a30834db773d2bd0acc1049355d15c9e12`. This round changes only the window. Sync, repository writes, merge-time reads, and the CLI contract are unchanged from [round 2](report-r2.md).

## What changed

- Saved here only and Sync failed use amber. Disagreements use the stronger orange. The titles are bold and use the same accent as the border.
- The header uses the corresponding amber or orange dot and bold text. Synced keeps its green dot and has no banner. I checked the rendered weight: on Linux the bundled variable font could draw medium and bold identically, so these labels use a family with a distinct bold face. Other UI text keeps its font.
- Set up the repository is back on the no-repository banner. It opens an inline panel with two commands and a Copy button for each. Escape and Close return to settings. The panel does not create a repository, run a command, or accept a URL. Projects stored only on this machine do not get a setup button.

## Captures

Captured: 4a4df6388cfc3f5d7df8e9b5819b324373fb0b4b 26950ab0d37dd6d52534cd7c80ef83846c8e8f20

[Manifest](evidence/manifest.json). The before binary was rebuilt from cached `origin/main`. Both sides use the same made-up project, settings, size, and theme. I compared each with the approved PNG pinned at `f65480681af3d546457f800ff9c89ae24e570103`.

All five retain the shipped settings layout approved in round 2: Back, the read-only template summary, grouped steps, radio choices, and the existing chrome and footer. The fixture uses `music-app`, `studio`, and `laptop`. It does not seed the mockup's other projects, custom step, or running builds.

| Capture | Side-by-side with option A |
| --- | --- |
| `synced-1600` | Bold Synced with the green dot beside History. Neither view has a banner. The native Approve choices are radio rows rather than a select. |
| `here-only-1600` | Warm amber banner, bold amber title, amber badge dot, and Set up the repository at the right, as picked. The button opens inline instructions rather than creating the repository. The native button and radio rows are taller than the mockup controls. |
| `disagree-1600` | Warm orange banner with a bold orange title and an orange dot beside the bold count. Both questions name the machines, both values, and Applies now. The mockup says Using and labels the first row Approve before merging. Native controls leave less of the checklist above the fold. |
| `here-only-800` | The dark amber banner and bold status keep Try again to the right. The copy says to retry when back online. The shipped narrow layout shows the Approve pane and All steps instead of the mockup's two columns. |
| `disagree-800` | Both pairs of Keep buttons and their values fit under the orange title. The dot and count also fit beside History. The shipped layout uses All steps and a single pane; the full checklist scrolls below. |

The extra `after-r3-sync-failed-1600.png` has no option A equivalent. It uses the same amber treatment with neutral text and Try again. The setup panel was also opened in the native fixture (`/var/tmp/docket-n0r.9-settings-sync/here-only-1600-mw61rbsp/setup-panel.png`); the approved banner capture keeps it closed.

## Evidence and review notes

- Standards. The setup panel has an explicit open/closed state table. Copy effects go to Docket's clipboard helper, not a process runner. `repository_setup_copies_commands_and_escape_returns_to_settings` first failed at the missing setup button, then passed with both exact clipboard strings and no settings-directory write. All 11 settings input tests, including the 520 px example regression, passed. Workspace Clippy passed with warnings denied.
- Spec. The five approved pairs and the failure extra are in the manifest. Native clicks confirmed that Keep still resolves only its own question and Try again still sends the offline save to the other machine. The sync behavior and owner-write checks from round 2 remain in the workspace gate. The window demonstrates the owner step without replacing it.
- Risk. No storage, wire format, concurrency, or public API changed. The setup panel has no write or execution path. `warning_banners_keep_warm_distinct_fills_and_readable_ink` checks warm, distinct fills and 4.5:1 contrast for the title, detail, and status dot against their backgrounds. Sampled title-to-fill contrast at 800 px was 5.81:1 for amber and 4.69:1 for orange. The header still uses text as well as color, and the shared banner groups each decision with its Keep buttons. No clipped question or action in the captured dark views. Forced colors and a hosted settings repository were not tested. No scratch window remains open.

## Try it

Native window, so there is no browser preview unit, walkthrough JSON, or video. In a desktop terminal run:

```sh
python3 /var/tmp/docket-n0r.9-settings-sync/capture.py --seed-only here-only-1600
```

Run the native-window command it prints. In Projects, open the gear for `music-app`, then click Set up the repository. You should see the two commands with Copy buttons. Press Escape to return to settings without changing them. The fixture uses a scratch project and an isolated data directory.

## Owner step: connect the private repository

Create an empty **private** Git repository. From a shared project's checkout on each machine, run the following. Replace `<ssh url>` with the repository's SSH URL and `<label>` with a different name for each machine. Use the same URL on every machine.

```sh
docket settings connect '<ssh url>' '<label>' --owner
docket settings sync --owner
```

The screen should say Synced or show the settings to decide. This build did not create a hosted repository or switch any real project.

## Final gate

Terminal `t951` exited 0 at `26950ab0d37dd6d52534cd7c80ef83846c8e8f20`. The [receipt](gates.json) records cached `origin/main` at `4a4df6388cfc3f5d7df8e9b5819b324373fb0b4b` and the exact gate command `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. Workspace tests took 553 seconds. Output: `gates feat/docket-n0r.9-settings-sync: ok`. The main-checkout `docket check` returned valid with no errors.

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.9 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The before-build copy was removed after capture. Nothing was pushed.

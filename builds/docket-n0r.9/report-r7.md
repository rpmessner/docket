# docket-n0r.9: keep Install and sync in the same settings screen

Local merge `c389798ff173d730b2d44148ca9b27d0625193cf` joins previous PR tip `7454c94a86a0b6a44941802ba16d27ba3253998a` and main `30602ff23f8e89db94595f1f3fdb112a87aba8cb`. Nothing was fetched or pushed.

The two conflicted window files retain main's Install row and command detection alongside this branch's sync badges, banners, and History. A project with a committed install declaration gets Always, Only for risky changes, and Never. Without a declaration it shows No install command and offers no edit controls. Install examples use the effective settings on this machine, as the other rule examples do. The merge changes neither command execution nor the sync repository format.

## Captures

Captured: 30602ff23f8e89db94595f1f3fdb112a87aba8cb c389798ff173d730b2d44148ca9b27d0625193cf

[Manifest](evidence/manifest.json): five matched native pairs and the neutral failure extra. All 11 PNGs were rebuilt and recaptured at 1600×640 or 800×640. Each is byte-identical to its round 6 counterpart. Approved option A images are pinned at `f65480681af3d546457f800ff9c89ae24e570103`.

| Capture | Comparison with the picked picture |
| --- | --- |
| `synced-1600` | Green dot and bold Synced beside History; neither has a banner. Native Approve uses radio rows, not a select. |
| `here-only-1600` | Amber dot and banner, bold title and badge, and Set up the repository at right. Native controls are taller; the button opens copy-only instructions. |
| `disagree-1600` | Orange title and banner and bold count beside History. Both values and Keep choices are visible. Native says Applies now instead of Using and Approve instead of Approve before merging. The taller controls leave less checklist above the fold. |
| `here-only-800` | Dark amber banner and Try again at right, with offline retry copy. Native uses the Approve pane and All steps rather than two columns. |
| `disagree-800` | Dark orange banner; both pairs of Keep buttons and the count fit. Native uses a single pane and All steps; the checklist scrolls below. |

The native views keep the shipped Back control, template summary, step groups, chrome, and footer. The scratch fixture uses `music-app`, `studio`, and `laptop`, not the mockup's other projects, custom step, or running builds. The neutral amber failure view has no mockup equivalent. Install is below the fold in the picked Approve views; the separate native checks opened it in both states.

## Review notes

- **Standards:** Both sides of the two conflicts are retained. Warnings-denied workspace Clippy and `git diff --check` passed. Focused checks passed: 87 core settings tests, 33 window settings tests, and 19 CLI contract, guard, and settings tests.
- **Spec:** `install_choices_preview_save_and_reset_against_the_template`, `install_without_a_command_offers_no_controls_or_keyboard_edits`, and `an_install_change_survives_another_machines_review_change` passed. Native checks showed both Install states with the Saved here only badge. The refreshed captures also exercised History while questions were open, Keep resolving only its own question, and Try again sending an offline save to laptop.
- **Risk:** The Install declaration is read from committed HEAD; opening the pane does not run it. The changes are confined to drawing and selection. No new persistence, public API, or lock behavior. Native checks used a scratch declaration and local bare Git only; no real install or hosted repository tested.

## Try it

Native window; no browser preview, walkthrough JSON, or video. Run `python3 /var/tmp/docket-n0r.9-settings-sync/capture.py --seed-only here-only-1600`, then run the command it prints. Open the gear for `music-app` in Projects and select **Install**. Expect the no-command message, no choices, and the amber sync badge. To try the choices, run the same seed command with `--install-check with-command` before `here-only-1600`; that seeds a committed declaration in a new scratch project. Opening Install should show all three choices and the examples.

### Owner step

Create one empty **private** Git repository, then run these commands from a shared project's checkout on each machine. Use the same SSH URL and a different label for each machine.

```sh
docket settings connect '<ssh url>' '<label>' --owner
docket settings sync --owner
```

**Set up the repository** copies these commands; it does not run them or create a repository.

## Final gate

Terminal `t100r` exited 0: `gates feat/docket-n0r.9-settings-sync: ok`. The [gate receipt](gates.json) pins main `30602ff23f8e89db94595f1f3fdb112a87aba8cb` and passing HEAD `c389798ff173d730b2d44148ca9b27d0625193cf`. All checks passed, including the workspace tests and cargo-deny. Main-checkout `docket check` returned valid with no errors. The worktree is clean; no scratch windows remain and the temporary baseline source and build were removed.

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.9 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

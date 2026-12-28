# docket-n0r.10: Move projects to settings

Base `3b2a074c235abd938ca3ba306c6e18086bc645a3`. Head `f1ad513c9a97e32af781b1f076ba7871603a365f` on `feat/docket-n0r.10-move-projects`. Commits `448f7b3c` (rule source and storage) and `f1ad513c` (window). Not pushed.

## What changed

- Project Settings compares the old type with the proposed settings. It names differences and offers **Confirm move** only when they match. An unreadable type uses Production, with the fallback stated in the comparison. A registry that cannot identify the project or its protected folders still blocks the move.
- Confirm checks the preview again, saves the imported document and extra protected folders, then keeps the old rules for builds already underway. It writes that project's `follows` marker last. **Return to type** removes only that marker while another project still uses its type. After the last move, neither the return control nor the move banner remains. New projects start on Production settings.
- `docket repo rules` and `docket pull show` use the followed document. `pull show --json` keeps its existing shape. The old source still applies before confirmation. No skills or Foreman files changed.

## Evidence

- Red: `cargo test -p docket-cli --no-default-features --locked --test receipt a_followed_project_merges_by_its_settings` failed at `repo rules must switch with pull show`. The focused core test failed because a Try it difference allowed confirmation. The window input test failed because **Compare before and after** was missing. Logs: `/var/tmp/docket-n0r.10-move-projects/{cli-red2,core-red3,window-red}.log`.
- Green: 64 CLI receipt tests, 7 move storage tests, and 55 project window tests. The scratch replay checks plain and protected changes, a missing gate, and visual and nonvisual stages for Production, Personal, Prototyping, and an unreadable type. It also drops the old registry's protected folder list after the move and checks that both CLI readers still honor the imported folders. The tests exercised a failed marker write, a stale preview, an offline project, an already-running build, and a restore from before the move.
- Captures: `~/dev/utils/docket-worktrees/docket-n0r.10-move-projects/builds/docket-n0r.10/evidence/manifest.json` maps all six changes to twelve 1200 px PNGs, captured at the base and head above. The private Sway replay verified that compare writes no marker, confirm writes one marker, and **Return to type** removes it. `/var/tmp/docket-n0r.10-move-projects/capture-final.log` records the replay.
- Pixel comparison against the picked `a5c617279b82f7bcf56d5b23dadd476343240cf5` PNGs found differences only in the right header where the prototype said **Example project**. The product uses **Project settings** or the build handler and **Saved here**. Every other pixel matched in all six crops. Bounds: `/var/tmp/docket-n0r.10-move-projects/pixel.log`.

## Review notes

- **Standards:** The move dialog declares its events and refusals in `docket_fsm`. Storage and comparison live in `settings/store/migration.rs`, outside the window. Fixed the short-window banner clipping an existing choice by putting the move status in the header on short, wide windows. The 520 px input test passes.
- **Spec:** All six approved states have captures. Acceptance 1 passed against made-up projects for all supported types. No owner project changed. Acceptance 11 is waiting on `sk-04s.9`, as agreed. The runner/coordinator labels are checked in Docket. Actual Foreman dispatch on unreadable-type fallback was not checked. Its current settings check reads the saved settings rows and does not use the fallback label.
- **Risk:** `settings/store/migration.rs:250` rechecks the preview and writes the marker after the document, last good copy, and old build rule copies. The failure and active-build tests exercised that ordering. Fixed two review findings: an offline registration cannot end the return window, and restoring a pre-move settings version cannot discard the imported folders. No open in-slice Critical findings. Replaying a real build remains the check for the dispatch contract.
- **UX:** The aligned rows preserve continuity. The existing Settings typography and colors match the approved light pictures. Only a matching comparison has a primary action, and the blocked state names the difference rather than relying on tint. Dark and high-contrast themes were not audited.

## Try it

Run the native scratch replay. It opens private headless Sway and gives you two PNGs per state. It never opens your Docket window or reads your project registry.

```sh
CAPTURE_SIDE=after python3 /var/tmp/docket-n0r.10-move-projects/capture.py /var/tmp/docket-n0r.10-move-projects/try moved-return moved-last
```

Open `try/after-moved-return-1600.png`, then `try/after-moved-last-1600.png` in that scratch folder. The first shows **Return to type** and one project still on its type. The second shows ordinary Settings with neither the button nor the move banner. Check the replay output for `Return to type removed the marker`.

The script seeds fresh Git projects and their settings under temporary HOME and XDG directories. For the blocked state it saves `try_it=never` in the scratch project before opening the comparison. Run the same command with `difference unreadable-type` in place of `moved-return moved-last` to see the blocked and Production fallback states. There is no web preview, database, walkthrough JSON, or video. The scratch windows have exited.

## Final gate

Gate terminal `t9mc` exited 0. `closeout.py gate` recorded three exit codes of 0 for `f1ad513c9a97e32af781b1f076ba7871603a365f` against `3b2a074c235abd938ca3ba306c6e18086bc645a3` in `~/dev/utils/docket/builds/docket-n0r.10/gates.json`. The final lines were `check_gate docket-n0r.10: ok` and `gates feat/docket-n0r.10-move-projects: ok`. Full log: `/var/tmp/docket-n0r.10-move-projects/gate.log`.

Commands recorded in order. Home paths are shown with `~`:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh
python3 -B -m unittest discover -s .agents/skills/verify-merge
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 python3 .agents/skills/verify-merge/verify-merge.py ~/dev/dotfiles/agents/claude-hooks ~/dev/utils/skills/pi/house-guard/index.ts
```

`docket check` passed with existing tracker warnings. The worktree is clean.

Command terminals for coordinator cleanup: `t9j4`, `t9j6`, `t9j9`, `t9js`, `t9jv`, `t9k1`, `t9kf`, `t9kh`, `t9kr`, `t9kt`, `t9kw`, `t9kx`, `t9ky`, `t9kz`, `t9m0`, `t9m1`, `t9m4`, `t9m5`, `t9m6`, `t9m8`, `t9mb`, `t9mc`, `t9md`. No child Pi sessions.

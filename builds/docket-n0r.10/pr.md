## Summary

- Project Settings compares the old type with the proposed settings. It names differences and offers **Confirm move** only when they match. An unreadable type uses Production, with the fallback stated in the comparison. A registry that cannot identify the project or its protected folders still blocks the move.
- Confirm checks the preview again, saves the imported document and extra protected folders, then keeps the old rules for builds already underway. It writes that project's `follows` marker last. **Return to type** removes only that marker while another project still uses its type. After the last move, neither the return control nor the move banner remains. New projects start on Production settings.
- **With settings sync (#633): a move changes only the machine where you confirm it.** Move, Return to type, the `follows` marker, the running-build copies and protected folders stay local, so no other machine switches rules or loses its Return option. Shared settings (template, custom steps, Install) still sync but take effect only where the project follows settings. Compare blocks a move when the shared template differs from the local type instead of replacing it. The Settings screen now also shows sync's **Saved here only** badge and setup banner above the move controls; the comparison views are unchanged.
- `docket repo rules` and `docket pull show` use the followed document. `pull show --json` keeps its existing shape. The old source still applies before confirmation. No skills or Foreman files changed.

Tickets: docket-n0r.10
Design: docket-n0r.10 docket-q-dbdbb52ed3bcb9df 6d8b5fe7f5ad4bf76146eb481b898b13b614770273a684ed64e3fd9ab21c7666 A: build as drawn
Visual change: docket-n0r.10/not-moved-1600: a project still on its type, with Compare before and after
Visual change: docket-n0r.10/before-after-1600: old type and proposed settings side by side, with Confirm move
Visual change: docket-n0r.10/difference-1600: a difference found: no Confirm, the difference named
Visual change: docket-n0r.10/unreadable-type-1600: an unreadable type moves over as Production, and says so
Visual change: docket-n0r.10/moved-return-1600: moved, with Return to type while another project still uses the type
Visual change: docket-n0r.10/moved-last-1600: after the last move: no return control and no move banner

## Try it

Run the replay from this machine. It starts private headless Sway and creates both projects, their visual tickets, and their factory type under temporary HOME and XDG directories. It does not open your Docket window or read your registry.

```sh
python3 -B /var/tmp/docket-n0r.10-move-projects/replay-r3.py \
  --reader after --scripts ~/dev/utils/skills/skills/dispatch/scripts \
  --evidence /var/tmp/docket-n0r.10-move-projects/try-r3
```

Open `harbor-maps-followed-never.png` and `ferry-notes-followed-always.png` in the output folder. In the visual example, Harbor Maps omits Try it and Ferry Notes includes Design. The console shows the corresponding skip result. This is a native check. There is no preview unit, URL, database, walkthrough JSON, or video.

## Evidence

Captured: 20981c3628badd49137d93188130ec69636087cf 60e7aa4f56c7b17060affb4149fda5df615b2d1c

- Red: `cargo test -p docket-cli --no-default-features --locked --test receipt a_followed_project_merges_by_its_settings` failed at `repo rules must switch with pull show`. The focused core test failed because a Try it difference allowed confirmation. The window input test failed because **Compare before and after** was missing. Logs: `/var/tmp/docket-n0r.10-move-projects/{cli-red2,core-red3,window-red}.log`.
- Green: 64 CLI receipt tests, 7 move storage tests, and 55 project window tests. The scratch replay checks plain and protected changes, a missing gate, and visual and nonvisual stages for Production, Personal, Prototyping, and an unreadable type. It also drops the old registry's protected folder list after the move and checks that both CLI readers still honor the imported folders. The tests exercised a failed marker write, a stale preview, an offline project, an already-running build, and a restore from before the move.
- Captures: `~/dev/utils/docket-worktrees/docket-n0r.10-move-projects/builds/docket-n0r.10/evidence/manifest.json` maps all six changes to twelve 1200 px PNGs, captured at the base and head above. The private Sway replay verified that compare writes no marker, confirm writes one marker, and **Return to type** removes it. `/var/tmp/docket-n0r.10-move-projects/capture-final.log` records the replay.
- Pixel comparison against the picked `a5c617279b82f7bcf56d5b23dadd476343240cf5` PNGs found differences only in the right header where the prototype said **Example project**. The product uses **Project settings** or the build handler and **Saved here**. Every other pixel matched in all six crops. Bounds: `/var/tmp/docket-n0r.10-move-projects/pixel.log`.

### Build readers after the move (acceptance 11, test projects)

The replay called the installed `launch.py` `stage_rules()` and `design_skip()`, and `closeout.py` `try_it_skip()`. The readers ran the real Docket CLI against two disposable projects. The native Docket window in private headless Sway performed each move. The replay checked the `follows` marker and read **What will happen** from the rendered window.

| Scratch project | Before move | After a matching move | After editing followed settings | Window after the edit |
| --- | --- | --- | --- | --- |
| Harbor Maps | Try it applies. A saved `try_it=never` does not yet change the type's answer. | Try it still applies. | With `try_it=never`, `try_it_skip()` returns `('try_it', 'never')`. With `always`, the skip goes away. | **Design and review run.** Restoring `always` adds Try it back. |
| Ferry Notes | Design applies. A saved `design=never` does not yet change the type's answer. | Design still applies. | With `design=never`, `design_skip()` returns `('design', 'never')`. Restoring `always` requires design again. | **Review and try it run.** Restoring `always` adds design back. |

- Red: both replays exited 1 with the base CLI as the reader. They reached confirmation but still answered `always` after saving `never` on the moved project. Logs: `/var/tmp/docket-n0r.10-move-projects/r3-red.log` and `/var/tmp/docket-n0r.10-move-projects/r3-red-design.log`.
- Green: the head CLI passed both replays, exit 0. The log is `/var/tmp/docket-n0r.10-move-projects/r3-green.log`. The eight captures and OCR output are in `~/dev/utils/docket-worktrees/docket-n0r.10-move-projects/builds/docket-n0r.10/evidence/dispatch-replay/`.
- The six approved before/after pairs and `manifest.json` are unchanged. As recorded in `report-r2.md`, they match the picked 1200 px pictures outside the right-header placeholder text.

### Settings history after main moved

After merging the settings history (#631), a move and a Return to type both appear in History as **Moved from project type** and **Returned to project type**. The new history test failed before the fix. 64 core settings, 64 CLI receipt and 58 project window tests pass.

**Not verified:** the owner's own run on a real project and ticket (acceptance 11 end to end), for after merge. Foreman's runner on the unreadable-type fallback is unchecked.


## Merge Danger

**Door:** two-way

**Blast Radius:** moderate

Nothing moves until the owner confirms a project; until then the type still applies. Confirm writes the `follows` marker last, and Return to type removes it while another project still uses the type. `pull show --json` keeps its shape; `repo rules` and `pull show` read the followed document after a move.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

# Brief: docket-n0r.10

## This build
- Ticket: docket-n0r.10
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.10-move-design on design/docket-n0r.10-move
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.10-move-design
- Base: 0d061683ebaf2460c65cac62e08e16584f37658c
- Report: ~/dev/utils/docket/builds/docket-n0r.10/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-n0r.10: the owner moves projects from types to settings one at a time. For each project they see before and after, and nothing switches until they confirm. Pictures only; the owner picks before any build.


## Read first
- `AGENTS.md`; `docket show docket-n0r.10` (including its notes) and `docket show docket-n0r` in `~/dev/utils/docket`.
- Spec `docs/specs/project-settings.md` (decisions 2, 47, 48 and 49; acceptance checks 1 and 11) and design pack `docs/specs/project-settings.design.md`.
- The settings screen on main, `crates/docket-window/src/view/picker/settings/`, and the Projects menu and settings screen from docket-n0r.5, n0r.13 and n0r.15. Match the look in `builds/docket-n0r.5/report-r4.md` and `builds/docket-n0r.15/report*.md`. Where the type button lives today: "Change type" in the settings header.
- `builds/docket-n0r.3/report*.md`: the follows marker that confirming writes.


## Tickets
docket-n0r.10

## Skills
- No tests: a throwaway prototype.
- `prototype` on this throwaway branch, `ux-critique`, `ui-patterns` (the confirm action, the difference-found state, what's left after the last project moves).
- `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- States to picture (from the ticket): not moved; before and after side by side, with a confirm button; a difference found, with no confirm button and what differs said plainly; moved.
- Also show: a project whose type can't be read moves over as Production, and the view says so; extra protected folders move with the project; the screen says whether the runner or the coordinator handles the project.
- Going back to the type stays possible until the last project has moved; picture where that lives. After the last move, the type button is gone.
- No tab bars. Tight crops. One control does one thing: confirm only confirms. Made-up projects only, labelled as examples; no invented people ("Set by you", not a name). One option unless the layout genuinely differs; say why if you give more.


## Scope and boundaries
- A throwaway prototype in the real window's code, with made-up data, captured in a private headless Sway, never the owner's real window. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`; if sccache clients sit idle for 10 minutes, rerun your own command with `RUSTC_WRAPPER=`. Temp files under `/var/tmp`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. Create new files with the write tool and change them with the edit tool (no heredocs or `sed -i` in the worktree).
- Running siblings: docket-n0r.8 (custom steps on the settings screen), docket-n0r.16 (install choice), docket-nwi.63, docket-nwi.64, docket-geg. Open PRs on the settings screen: docket-n0r.6 (history), docket-n0r.7 (ticket rules), docket-n0r.9 (sync banners). Don't depend on them.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: the branch is thrown away at retire.
- At most 10 pictures. Save each as `.pi/design/docket-n0r.10/<change>/<file>.png`, one folder per state (for example `not-moved-1600/`, `before-after-1600/`, `difference-1600/`, `moved-1600/`, `unreadable-type-1600/`). Each folder holds `before-<change>.png` (today's screen in the same state, or the nearest one) and one `<option letter>-<change>.png` per option. Unique basenames. 1600 light; 800 dark only where narrow changes the layout.
- Write a draft report at the report path first (options, changes, findings, no Image: lines).
- Send `[docket-n0r.10 images] <folder>` with one line per picture to the coordinator. Once it returns the pinned commit, add one `Image:` line per picture in the order given and send `[docket-n0r.10 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n0r.10 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-n0r.10-move-design. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

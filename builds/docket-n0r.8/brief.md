# Brief: docket-n0r.8

## This build
- Ticket: docket-n0r.8
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.8-steps-design on design/docket-n0r.8-steps
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.8-steps-design
- Base: 0d061683ebaf2460c65cac62e08e16584f37658c
- Report: ~/dev/utils/docket/builds/docket-n0r.8/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-n0r.8: let the owner add their own steps to a project's path on the project settings screen (for example building samples before the pull request, or installing after the merge), and show what the screen and the ticket say when a step passes, fails or runs out of time. Pictures only; the owner picks before any build.


## Read first
- `AGENTS.md`; `docket show docket-n0r.8` and `docket show docket-n0r` in `~/dev/utils/docket`.
- Spec `docs/specs/project-settings.md` (decisions 13, 14 and 16, including the install wording) and design pack `docs/specs/project-settings.design.md`.
- The settings screen on main: `crates/docket-window/src/view/picker/settings/` and its tests. `builds/docket-n0r.2/report*.md`: custom steps already exist in the stored format and the preview (an added step is stricter; a removed or changed step is looser), but nothing adds one yet.
- How the rows look and work today (Approve, Try it, Install): choices, Template + Use this, changed pill, Preview and save. The pictures in `builds/docket-n0r.5/report-r4.md` and `builds/docket-n0r.13/report.md` are the look to match.
- The ticket page on main, where a step's result would show.


## Tickets
docket-n0r.8

## Skills
- No tests: a throwaway prototype.
- `prototype` on this throwaway branch, `ux-critique`, `ui-patterns` on the result (field errors, empty state, failure wording). Add a short section to the design pack only if steps need words the pack doesn't have.
- `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- States to picture (from the ticket): no steps, adding a step, a missing or invalid field, passed, failed, ran out of time. Also: a project whose install is written instructions says so until the owner replaces it with a step.
- Docket's own stages stay as they are; release targets are out of scope.
- No tab bars. Tight crops. One control does one thing. Made-up data says so; no invented people ("Set by you", not a name). One option unless the layout genuinely differs; say why if you give more.


## Scope and boundaries
- A throwaway prototype in the real window's code, with made-up data, captured in a private headless Sway, never the owner's real window. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`; if sccache clients sit idle for 10 minutes, rerun your own command with `RUSTC_WRAPPER=`. Temp files under `/var/tmp`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. Create new files with the write tool and change them with the edit tool (no heredocs or `sed -i` in the worktree).
- Running siblings: docket-nwi.22 (live-week note and README) is building. Open PRs touch the settings screen and the ticket page (docket-n0r.6 history, docket-n0r.7 ticket rules, docket-n0r.9 sync banners); don't depend on them. docket-n0r.16 (install setting) is about to build.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: the branch is thrown away at retire.
- At most 10 pictures. Save each as `.pi/design/docket-n0r.8/<change>/<file>.png`, one folder per state (for example `no-steps-1600/`, `add-step-1600/`, `invalid-field-1600/`, `step-results-1600/`, `ticket-failed-1600/`, `install-instructions-1600/`). Each folder holds `before-<change>.png` (today's screen in the same state, or the nearest one) and one `<option letter>-<change>.png` per option. Unique basenames. 1600 light; 800 dark only where narrow changes the layout.
- Write a draft report at the report path first (options, changes, findings, no Image: lines).
- Send `[docket-n0r.8 images] <folder>` with one line per picture to the coordinator. Once it returns the pinned commit, add one `Image:` line per picture in the order given and send `[docket-n0r.8 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n0r.8 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-n0r.8-steps-design. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

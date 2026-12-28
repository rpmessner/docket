# Brief: docket-n0r.16

## This build
- Ticket: docket-n0r.16
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.16-install-design on design/docket-n0r.16-install
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.16-install-design
- Base: 7c219d3f890caf521c47e23b08b526dfc45ba2ef
- Report: ~/dev/utils/docket/builds/docket-n0r.16/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-n0r.16: let the owner choose the install setting (Always, Only for risky changes, Never) in the Install row of the project settings screen, which today reads "Written in the project's instructions". Pictures only; the owner picks before any build.


## Read first
- `AGENTS.md`; `docket show docket-n0r.16` and `docket show docket-n0r` in `~/dev/utils/docket`.
- Spec `docs/specs/project-settings.md` (decision 12: install) and design pack `docs/specs/project-settings.design.md`.
- The settings screen on main: `crates/docket-window/src/view/picker/settings/` and its tests; the install setting from docket-n0r.13 (`builds/docket-n0r.13/report.md`, merged in #629): values, template defaults (all Always), and the preview wording `Install: Always → Only for risky changes`.
- How the other rows look and work today (Approve, Try it): choices as radio rows, Template + Use this, changed pill, Preview and save. `builds/docket-n0r.5/report-r4.md` pictures are the look to match.


## Tickets
docket-n0r.16

## Skills
- No tests: a throwaway prototype.
- `prototype` on this throwaway branch, `ux-critique`, `ui-patterns` on the result. Add a short section to the design pack only if install needs words the pack doesn't have.
- `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Install behaves like the other rows: same choice controls, Template + Use this, changed pill, preview and save. It sits under "After the merge" where it is today.
- "Only for risky changes" means the same risk checklist as the other rows. Say what Never means plainly (nothing installs after a merge; how the owner installs by hand is not this ticket).
- A project with no install command in its instructions: picture what the row says then.
- No tab bars. Tight crops. One control does one thing. One option unless the layout genuinely differs; say why.


## Scope and boundaries
- A throwaway prototype in the real window's code, with made-up data, captured in a private headless Sway, never the owner's real window. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`; if sccache clients sit idle for 10 minutes, rerun your own command with `RUSTC_WRAPPER=`. Temp files under `/var/tmp`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. Create new files with the write tool and change them with the edit tool (no heredocs or `sed -i` in the worktree).
- Running siblings: none building; open PRs touch the settings screen (docket-n0r.6 history, docket-n0r.9 sync banners); don't depend on them.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: the branch is thrown away at retire.
- At most 8 pictures. Save each as `.pi/design/docket-n0r.16/<change>/<file>.png`, one folder per state (for example `install-1600/`, `preview-1600/`, `no-command-1600/`, `install-800/`). Each folder holds `before-<change>.png` (today's screen in the same state) and one `<option letter>-<change>.png` per option. Unique basenames. 1600 light; 800 dark only where narrow changes the layout.
- Write a draft report at the report path first (options, changes, findings, no Image: lines).
- Send `[docket-n0r.16 images] <folder>` with one line per picture to the coordinator. Once it returns the pinned commit, add one `Image:` line per picture in the order given and send `[docket-n0r.16 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n0r.16 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-n0r.16-install-design. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

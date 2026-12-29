# Brief: docket-n0r.6

## This build
- Ticket: docket-n0r.6
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.6-history-design on design/docket-n0r.6-history
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.6-history-design
- Base: ba5498a30834db773d2bd0acc1049355d15c9e12
- Report: ~/dev/utils/docket/builds/docket-n0r.6/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-n0r.6: settings history and restore, and the states where settings can't be read or were changed elsewhere, on the project settings screen that docket-n0r.5 built (now on main). Pictures only; the owner picks before any build.


## Read first
- `AGENTS.md`; `docket show docket-n0r.6` and `docket show docket-n0r` in `~/dev/utils/docket`.
- Spec `docs/specs/project-settings.md` (decisions 3, 40, 42, 43, 53) and design pack `docs/specs/project-settings.design.md`.
- The settings screen as merged in #624: `crates/docket-window/src/view/picker/settings/` and its tests; `builds/docket-n0r.5/report-r4.md` and its pictures (the look to match).


## Tickets
docket-n0r.6

## Skills
- No tests: a throwaway prototype.
- `design-pack` for the new states (add a section to the pack; don't rewrite it), `prototype` on this throwaway branch, `ux-critique`, `ui-patterns` (error and empty states) on the result.
- `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Build on the merged settings screen and its History button; match its type, colours and parts.
- States to picture: History list (with entries, and empty: its own words); restore an earlier version (it becomes a new entry, through the same preview); settings can't be read (shows the last good copy, its age, and no Save); no good copy left (says everything needs your Approve); a save that finds newer settings (shows a new preview and saves nothing); what an updated template would change, before it does.
- No tab bars. Tight crops. One control does one thing.
- Offer 2 options only where the layout genuinely differs (for example History as a side panel vs. a full pane); otherwise one option and say why.


## Scope and boundaries
- A throwaway prototype in the real window's code (preferred), with made-up data, captured in a private headless Sway, never the owner's real window. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`. Temp files under `/var/tmp`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. Write files with the edit tool only (no heredocs or `sed -i` in the worktree).
- Running siblings: docket-n0r.7 (design round, per-ticket rules), docket-n0r.13 (install setting, core and CLI), docket-n0r.15 (model defaults page).


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: the branch is thrown away at retire.
- Design pack section in `~/dev/utils/docket/builds/docket-n0r.6/evidence/design-pack.md`.
- At most 16 pictures. Save each as `.pi/design/docket-n0r.6/<change>/<file>.png`, one folder per state (for example `history-1600/`, `unreadable-1600/`). Each folder holds `before-<change>.png` (today's screen in the nearest state) and one `<option letter>-<change>.png` per option. Unique basenames. 1600 light; 800 dark only where narrow changes the layout. Say which states you left out.
- Write a draft report at the report path first (options, changes, findings, no Image: lines).
- Send `[docket-n0r.6 images] <folder>` with one line per picture to the coordinator. Once it returns the pinned commit, add one `Image:` line per picture in the order given and send `[docket-n0r.6 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n0r.6 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-n0r.6-history-design. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

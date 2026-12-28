# Brief: docket-8xg.1

## This build
- Ticket: docket-8xg.1
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-8xg.1-pause-design on design/docket-8xg.1-pause
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-8xg.1-pause-design
- Base: 43534e08d5c188a916a023470742feadb6721a35
- Report: ~/dev/utils/docket/builds/docket-8xg.1/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-8xg.1: Pause and Resume for an epic or ticket, drawn on the real window with made-up tickets. Nothing new starts while paused, the approval stays, and builds already begun finish. Pictures only; the owner picks before any build.


## Read first
- `AGENTS.md`; `docket show docket-8xg.1` and `docket show docket-8xg` in `~/dev/utils/docket`.
- Spec `docs/specs/triage.md` (decisions 7 to 11, 13, 18, 21, 24 and 25; checks 3, 4 and 6) and design pack `docs/specs/triage.design.md` (its state model for pause, and the change list row for a ticket's own page).
- `docs/specs/controls.md` decision 15: Do first is the button once a ticket is approved, and Pause is behind "⋯". docket-euh.5 isn't built yet, so draw Pause beside Approval, as the ticket says, and say so in the report.
- The new control look in #647 (docket-euh.1, not merged yet): draw on main's controls, and note anywhere the new look would change the picture.
- A ticket's own page on main: `crates/docket-window/src/view/` (the ticket detail view).


## Tickets
docket-8xg.1

## Skills
- No tests: a throwaway prototype.
- `prototype` on this throwaway branch, `ux-critique`, `ui-patterns` (the confirm question with counts, the paused state, Resume).
- `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- States to picture: an approved ticket with Pause available; the question before pausing an epic, with its counts (running builds that finish, tickets that won't start); a paused epic and a paused ticket on their pages, saying what's paused, by whom and until when; a pause until another ticket is done; after Resume.
- Layout B, three columns (docket-q-db5bb66eb61e8e7a), for anything on Triage.
- No tab bars. Tight crops. One control does one thing. Made-up tickets only, labelled as examples; no invented people ("Paused by you"). One option unless the layout genuinely differs; say why if you give more.


## Scope and boundaries
- A throwaway prototype in the real window's code, with made-up data, captured in a private headless Sway, never the owner's real window. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`; if sccache clients sit idle for 10 minutes, rerun your own command with `RUSTC_WRAPPER=`. Temp files under `/var/tmp`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. Create new files with the write tool and change them with the edit tool (no heredocs or `sed -i` in the worktree).
- Running siblings: docket-z06, docket-4a0, docket-n0r.7, docket-n0r.8. Open PRs touching the window: #647 (control look), #648 (settings move), #642, #633. Don't depend on them.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: the branch is thrown away at retire.
- At most 12 pictures, separate files. Save each as `.pi/design/docket-8xg.1/<change>/<file>.png`, one folder per state (for example `ticket-approved-1600/`, `pause-question-1600/`, `epic-paused-1600/`, `ticket-paused-1600/`, `paused-until-1600/`, `resumed-1600/`). Each folder holds `before-<change>.png` (today's screen in the same state, or the nearest one) and one `<option letter>-<change>.png` per option. Unique basenames. 1600 light; 800 dark only where narrow changes the layout.
- Write a draft report at the report path first (options, changes, findings, no Image: lines).
- Send `[docket-8xg.1 images] <folder>` with one line per picture to the coordinator. Once it returns the pinned commit, add one `Image:` line per picture in the order given and send `[docket-8xg.1 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-8xg.1 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-8xg.1-pause-design. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

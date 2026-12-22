# Brief: docket-e8q

## This build
- Ticket: docket-e8q
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/menubar on design/docket-e8q-menu-bar
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): menubar
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-e8q/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-e8q, prepared on Linux for capture on the Mac: write a throwaway prototype that gives docket the standard macOS menu bar (a docket menu with Hide and Quit, Edit with Cut, Copy, Paste and Select All, Window with Minimize and Close Window, each showing its shortcut) built from the shortcut table docket-nm3 added, plus a capture script that the work_mac docket session will run to take the pictures. No product change is published or merged.


## Read first
- `AGENTS.md`; `docket show docket-e8q` and `docket question show docket-q-91a870eb437931c4` (the owner picked A: a design round here, captures on work_mac) in `~/dev/utils/docket`. Find nm3's shortcut table and how the window starts on macOS (`cx.set_menus` in GPUI).


## Tickets
docket-e8q

## Skills
- `prototype` on branch `design/docket-e8q-menu-bar`; `design-pack` for the options and the change keys.
- `verify-before-claiming`.


## Decisions already made
- The owner picked A on docket-q-91a870eb437931c4: you write the prototype and a capture script; I push your design branch; the work_mac docket session builds it and runs only that script, with made-up data, and sends the pictures back.
- The capture script must be self-contained and safe on someone else's Mac: it uses a scratch HOME and a scratch repo with made-up projects, never reads or writes the real docket registry or any real repo, and starts and stops only the docket it built. It takes macOS screenshots of the window with each menu open (screencapture -l with the window id, or the window's own frame) at one window size, light and dark if the system theme can be switched without touching the user's settings; otherwise light only, and say so.
- Options: one standard menu bar is the expected answer; offer a second only if there's a real choice (for example whether Window lists open docket windows). Name the change keys in report.md (one per menu shown open: docket-menu, edit-menu, window-menu), with the file each picture should land at.
- You can't run macOS here: compile-check the macOS code path as far as Linux allows, keep the prototype small, and say plainly in report.md what is unverified until work_mac runs it.
- The cached origin ref is current at launch; builds can't fetch. Don't push; tell me the branch and commit when it's ready, and send me report.md's path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published. Save each picture as .pi/design/<ticket>/<state-slug>/<option-slug>.png (every picture a distinct file; picture only states that differ between options, within 16 pictures), send `[docket-e8q images] <folder>`, then write the report with one Image line per picture once the coordinator sends the pr-assets commit.
- Report sent as `[docket-e8q report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-e8q --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/menubar. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

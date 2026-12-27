# Brief: docket-n0r.5

## This build
- Ticket: docket-n0r.5
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.5-settings-screen on design/docket-n0r.5-settings-screen
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.5-settings-screen
- Base: ff3339fb019f02d9e533e674e30bc3acde009d84
- Report: ~/dev/utils/docket/builds/docket-n0r.5/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Design round for docket-n0r.5, the project settings screen. Show the owner every state of the screen in the real window's look (layout D, already picked), wide and narrow, light and dark, so they can confirm the pictures before it is built. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-n0r.5` (its checklist names the states) and `docket show docket-n0r` in `~/dev/utils/docket`.
- Spec `docs/specs/project-settings.md` decisions 1, 5, 16, 31, 43, 47, 51-55 (decision 53 has the states' words); design pack `docs/specs/project-settings.design.md`. Layout D was picked in docket-q-375584c9ba986faf; its mockups are in `~/.cache/owner-chat/settings-mockups` (read only).
- docket-n0r.9's picked sync status (docket-q-9f3783d66dae7568, option A: status beside History, banner under the header) for where sync state will go later; don't draw it here beyond "saved on this machine only".
- The window's existing screens and theme (`crates/docket-window/src/view/`, `theme.rs`) and `docket settings show --json` for real field names.


## Tickets
docket-n0r.5

## Skills
- No tests: a throwaway prototype.
- `prototype` on this throwaway branch; `ux-critique` and `ui-patterns` on the result.
- `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Layout D. No tab bars. One control does one thing.
- States, each at 1600 light and 800 dark: loading, new project, everyday, unsaved, preview, saving failed, saved on this machine only (decision 53's words).
- The first "What will happen" example stays visible while a setting changes, also in a short window: show one short-window picture.
- No real project can switch to settings from this screen.
- Opened from the Projects menu.


## Scope and boundaries
- A throwaway prototype in the real window's code if practical (preferred, so the pictures match what gets built); otherwise say why and mock it.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail from builds; use cached `origin/main`.
- Capture in a private headless Sway with made-up data, never the owner's real window. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings: docket-n0r.4 (Go readiness), docket-n0r.11 (pull request line count).


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published.
- The question tool takes at most 16 pictures, as before/after pairs per change. Save each picture as `.pi/design/docket-n0r.5/<change>/<file>.png`, one folder per change, where a change is one state at one width (for example `everyday-1600/`). Each folder holds `before-<change>.png` (today's nearest screen, the Projects menu, or "new") and `a-<change>.png`. Every basename unique. Pick the most telling 8 changes or fewer; say which states you left out and why.
- Write a draft report at the report path first (changes, findings, no Image: lines). Save `design-question.json` beside it.
- Send `[docket-n0r.5 images] <folder>` with one line per picture to the coordinator.
- Once the coordinator returns the pinned commit, add one `Image:` line per picture in the order given and send `[docket-n0r.5 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n0r.5 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-n0r.5-settings-screen. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

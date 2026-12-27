# Brief: docket-n0r.15

## This build
- Ticket: docket-n0r.15
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.15-model-design on design/docket-n0r.15-model-defaults
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.15-model-design
- Base: 9fc4a0af8f82f4fdcea17a57fa65196d1c448f19
- Report: ~/dev/utils/docket/builds/docket-n0r.15/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-n0r.15: a small settings page in the docket window where the owner picks the default model for builds, coordinators and chats. Show the owner every state in the real window's look so they can pick before it is built. No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-n0r.15` and `docket show docket-n0r` in `~/dev/utils/docket` (the checklist names the states).
- skills `sk-0kq.4` (the settled defaults) and `sk-0kq.2` (harnesses without guards aren't offered for coordinators or chats): `docket show sk-0kq.4` and `docket show sk-0kq.2` in `~/dev/utils/skills`.
- How dispatch picks models today: `~/dev/utils/skills/skills/dispatch/models.md`, `python3 ~/dev/utils/skills/skills/dispatch/scripts/launch.py model show`.
- The project settings screen being built now (docket-n0r.5, picked option B for the Projects menu; round 1 settings pictures in `builds/docket-n0r.5/report.md`), so this page matches the window's settings look. The window's theme and views: `crates/docket-window/src/view/`, `theme.rs`.


## Tickets
docket-n0r.15

## Skills
- No tests: a throwaway prototype.
- `design-pack` (data, states, flow for the three choices and their fallback), `prototype` on this throwaway branch, `ux-critique`, `ui-patterns` and `ui-patterns`' copy rules on the result.
- `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Three choices: builds, coordinators, chats. Each lists only models this machine can start for that kind of session.
- Only the owner can change them; agents are refused (show what an agent sees only if the page shows it).
- A limited or missing model falls back as today, and the page says so.
- No tab bars. One control does one thing. Tight crops.
- Give 2 options if there is a real layout choice (for example where the page lives: its own page vs a section beside project settings); one option is fine if the layout is obvious. Say which.


## Scope and boundaries
- A throwaway prototype in the real window's code if practical; otherwise say why and mock it.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail from builds; use cached `origin/main`.
- Capture in a private headless Sway with made-up data, never the owner's real window. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`. Temp files under `/var/tmp`.
- Running siblings: docket-n0r.5 (settings screen and Projects menu, window), docket-075, docket-n0r.12, docket-n0r.14, docket-cfm, docket-q9m.1, docket-q9m.2.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published.
- Design pack at `~/dev/utils/docket/builds/docket-n0r.15/evidence/design-pack.md`.
- States: everyday, saving failed, a limited model, a missing model; wide (1600 light) and narrow (800 dark). At most 16 pictures in total. Save each as `.pi/design/docket-n0r.15/<change>/<file>.png`, one folder per change (one state at one width, e.g. `everyday-1600/`). Each folder holds `before-<change>.png` (today's nearest screen, or the settings entry point) and one `<option letter>-<change>.png` per option. Every basename unique. Crop to the page, no stray window around it.
- Write a draft report at the report path first (options, changes, findings, no Image: lines). Save `design-question.json` beside it.
- Send `[docket-n0r.15 images] <folder>` with one line per picture to the coordinator.
- Once the coordinator returns the pinned commit, add one `Image:` line per picture in the order given and send `[docket-n0r.15 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n0r.15 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-n0r.15-model-design. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

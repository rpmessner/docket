# Brief: docket-n0r.5

## This build
- Ticket: docket-n0r.5
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.5-projects-menu on design/docket-n0r.5-projects-menu
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.5-projects-menu
- Base: 3d5e5f8e448db275bdadbfc3ab6ef33d63c7da5e
- Report: ~/dev/utils/docket/builds/docket-n0r.5/report-r2.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Second design round for docket-n0r.5. The owner answered the first round's question (docket-q-7135f5196a536c46) with "Change something first". Their words: "in the projects dropdown menu, the production/prototype dropdown can probably go away now, replaced by the individual settings; the park & pin buttons can be icons, as can the settings button; reordering can be drag & drop; bring back interface could be cleaner; do a full /design-pack and give me some options for the redesign; the settings pages themselves are great". So: keep the settings screen as drawn in round 1, and redesign the Projects menu. Give 2 or 3 distinct options for it.


## Read first
- `AGENTS.md`; `docket show docket-n0r.5` and `docket show docket-n0r` in `~/dev/utils/docket`.
- `docket question show docket-q-7135f5196a536c46 --json` (round 1's options and the owner's answer) and round 1's report and pictures under `~/dev/utils/docket/builds/docket-n0r.5/`.
- Spec `docs/specs/project-settings.md` and design pack `docs/specs/project-settings.design.md`.
- Today's Projects menu in `crates/docket-window/src/view/` (find the menu with the type dropdown, park, pin, reorder and bring-back controls) and `theme.rs`.


## Tickets
docket-n0r.5

## Skills
- No tests: a throwaway prototype.
- `design-pack` (a full pack, as the owner asked), `prototype` on this throwaway branch, `ux-critique`, `ux-laws` and `ui-patterns` on the result.
- `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- The settings screen itself stays as round 1 drew it. Don't redraw it except where the menu opens it.
- In the Projects menu: the production/prototype type dropdown goes away; individual settings replace it. Park, pin and settings become icon buttons (each with a tooltip; one control does one thing). Reordering becomes drag and drop. Bring back gets a cleaner interface.
- No tab bars. Tight crops.
- Each option must differ in a way the owner can choose between (for example layout of a row, where the icons sit, how parked projects and bring back are shown), not just colour.
- What happens to a project that today uses the type dropdown before it follows settings is a spec question: if the pictures need an answer, ask the coordinator.


## Scope and boundaries
- A throwaway prototype in the real window's code if practical (preferred); otherwise say why and mock it.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail from builds; use cached `origin/main`.
- Capture in a private headless Sway with made-up data, never the owner's real window. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings: docket-n0r.4 (Go readiness, regating for merge).


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published.
- The design pack goes in `~/dev/utils/docket/builds/docket-n0r.5/evidence/design-pack.md` (replace round 1's; keep its settings-screen views).
- The question tool takes at most 16 pictures. The first option holds the before pictures. Save each picture as `.pi/design/docket-n0r.5/<change>/<file>.png`, one folder per change, where a change is one menu state (for example `menu-open/`, `menu-dragging/`, `menu-parked/`). Each folder holds `before-<change>.png` (today's menu in that state, or "new") and one `<option letter>-<change>.png` per option. Every basename unique. Use 1600 light; add an 800 dark picture only where narrow changes the layout. Stay within 16 pictures in total; say which states you left out.
- Write a draft report at the report path first (options, changes, findings, no Image: lines). Save `design-question.json` beside it.
- Send `[docket-n0r.5 images] <folder>` with one line per picture to the coordinator.
- Once the coordinator returns the pinned commit, add one `Image:` line per picture in the order given and send `[docket-n0r.5 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n0r.5 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-n0r.5-projects-menu. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

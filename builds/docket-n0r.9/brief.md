# Brief: docket-n0r.9

## This build
- Ticket: docket-n0r.9
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.9-settings-sync on design/docket-n0r.9-settings-sync
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.9-settings-sync
- Base: 4ec87cbd106159d0ea6c55792b26993bea784f27
- Report: ~/dev/utils/docket/builds/docket-n0r.9/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Design round for docket-n0r.9. Show the owner, in pictures, how the project settings screen tells them where their settings stand across machines: synced, saved here only (offline or before the private repository exists), and two machines disagree (the question asking which to keep). No product change is published or merged from this round.


## Read first
- `AGENTS.md`; `docket show docket-n0r.9` in `~/dev/utils/docket` (its checklist names the states to picture).
- `docs/specs/project-settings.md` (decisions 35, 36, 41, 42, 50) and `docs/specs/project-settings.design.md`: the sequence near line 277 and the "not drawn" list near line 361 ("Changed elsewhere", "Saved, not synced").
- What `docket settings` (merged in #608) shows today, and the window's settings or project screens under `crates/docket-window/src/view/`.


## Tickets
docket-n0r.9

## Skills
- No tests: a throwaway prototype.
- `prototype` on this throwaway branch; `ux-critique` and `ui-patterns` (status and error states) on the result.
- `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- States to picture: synced; saved here only (says it has not reached the other machines yet, and when no private repository exists yet, says settings stay on this machine); two machines disagree (the stricter value applies meanwhile, and the owner is asked which to keep).
- Up to two options for where and how the sync state and the disagreement question show; say which you recommend. No tab bars. One control does one thing.
- Leave alone: projects that exist only on one machine, moving projects over (docket-n0r.10), history (docket-n0r.6).
- If the settings screen doesn't exist yet in the window (docket-n0r.5 is not built), mock the states on the nearest real surface and say so; don't build the screen.
- Each state at 1600 light and 800 dark.


## Scope and boundaries
- A throwaway prototype: no tests required, nothing kept.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail from builds; use cached `origin/main`.
- Capture in a private headless Sway with made-up data, never the owner's real window. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`.
- Running siblings: docket-s24.1 (GitHub refusal log, awaiting approval), docket-cuj (projects menu) and docket-yxv (Graph lines) regating. No shared files expected.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: a design round's branch is thrown away at retire and never published.
- Save each picture as `.pi/design/docket-n0r.9/<change>/<file>.png`. A change is one screen area at one width (for example `sync-1600/`), holding `before-…`, `a-…`, `b-…` pictures of every state. Every PNG basename is unique across all folders (for example `a-synced-1600.png`). Crop tightly to the part that changes. At most 14 pictures.
- Write a draft report at the report path first (option and change names, the findings, no Image: lines). Save `design-question.json` beside it: title, an ask that names every pictured change, options and recommendation.
- Send `[docket-n0r.9 images] <folder>` with one line per picture to the coordinator.
- Once the coordinator returns the pinned commit, add one `Image:` line per picture in the order given and send `[docket-n0r.9 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n0r.9 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-n0r.9-settings-sync. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

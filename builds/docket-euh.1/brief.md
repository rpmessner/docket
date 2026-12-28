# Brief: docket-euh.1

## This build
- Ticket: docket-euh.1
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-euh.1-controls-design on design/docket-euh.1-controls
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-euh.1-controls-design
- Base: 5147a8d6492cb21d91028c12e933b669b0d3845c
- Report: ~/dev/utils/docket/builds/docket-euh.1/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Design round for docket-euh.1: the owner's picked control look (buttons from look B, dropdowns from look A, tabs joined to the page, quiet icons), drawn on the real screens. The mockup shows only some screens; this round shows List, Graph, Backlog, the Review desk, project settings and results, so the owner sees every screen before the build. Pictures only; the owner picks before any build.


## Read first
- `AGENTS.md`; `docket show docket-euh.1` and `docket show docket-euh` in `~/dev/utils/docket`.
- Spec `docs/specs/controls.md` (decisions 1 to 3, 6 to 8, 17, 18 and 20; checks 1, 5 and 6) and design pack `docs/specs/controls.design.md`. If they aren't on main yet, read them from the main checkout `~/dev/utils/docket/docs/specs/`.
- The approved mockup `~/.cache/owner-chat/control-mockups/index.html`, and its "Every control" sheet for each kind and state. `shots/compare.png` in the same folder shows the picked look.
- Today's shared controls: `crates/docket-window/src/kit.rs` (`face` draws every control as one 32 px box), and screens that draw their own copies.


## Tickets
docket-euh.1

## Skills
- No tests: a throwaway prototype.
- `prototype` on this throwaway branch, `ux-critique` (greyscale: can a button, a dropdown and a tab still be told apart?), `ui-patterns`.
- `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- The look is picked and the spec approved: draw it as specified, one option (A: as specified). Don't redesign; if the spec leaves a screen-specific choice open, show it and say so in the report.
- Only the look changes: which buttons are on each screen, their words, links, Hide tickets and layout stay as they are.
- Results such as Approved stay flat, not buttons.
- No tab bars beyond what exists. Tight crops. Made-up projects and tickets only, labelled as examples; no invented people.


## Scope and boundaries
- A throwaway prototype in the real window's code, with made-up data, captured in a private headless Sway, never the owner's real window. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3`; if sccache clients sit idle for 10 minutes, rerun your own command with `RUSTC_WRAPPER=`. Temp files under `/var/tmp`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. Create new files with the write tool and change them with the edit tool (no heredocs or `sed -i` in the worktree).
- Running siblings: docket-n0r.16 (install setting), docket-n0r.10 and docket-n0r.8 (settings screen), docket-boo.2 and docket-boo.3 (ticket state), docket-nwi.67. Don't depend on them.


## Browser checks
None.


## Design
Design round: mockups only


## Done when
- No gate: the branch is thrown away at retire.
- At most 12 pictures. Save each as `.pi/design/docket-euh.1/<change>/<file>.png`, one folder per screen (for example `list-1600/`, `graph-1600/`, `backlog-1600/`, `review-1600/`, `settings-1600/`, `results-1600/`, plus `list-800-dark/` and one greyscale sheet `greyscale-1600/`). Each folder holds `before-<change>.png` (today's screen in the same state) and `A-<change>.png`. Unique basenames. 1600 light; 800 dark for one screen to show narrow and dark.
- Write a draft report at the report path first (changes per screen, findings, any open choice, no Image: lines).
- Send `[docket-euh.1 images] <folder>` with one line per picture to the coordinator. Once it returns the pinned commit, add one `Image:` line per picture in the order given and send `[docket-euh.1 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-euh.1 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-euh.1-controls-design. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

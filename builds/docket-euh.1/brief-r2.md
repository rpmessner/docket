# Brief: docket-euh.1

## This build
- Ticket: docket-euh.1
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-euh.1-controls on feat/docket-euh.1-controls
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-euh.1-controls
- Base: 5147a8d6492cb21d91028c12e933b669b0d3845c
- Report: ~/dev/utils/docket/builds/docket-euh.1/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-euh.1: build the picked control look as shared controls. Buttons are raised, dropdowns are a label and a value with a caret and no box (form dropdowns keep a border), tabs join the page below them, and icons stay quiet until reached. Every screen picks it up through the shared controls.


## Read first
- `AGENTS.md`; `docket show docket-euh.1` and `docket show docket-euh` in `~/dev/utils/docket`.
- Spec `docs/specs/controls.md` (decisions 1 to 3, 6 to 8, 17, 18 and 20; checks 1, 5 and 6) and design pack `docs/specs/controls.design.md`. If they aren't on main yet (#643), read them from the main checkout's `docs/specs/`.
- The approved pictures: question docket-q-db38132a1c6b5ce6, option A, pinned at `dc16632ae7a77f4e1dfe639c42edf2391f81c9f9` under `docket-euh.1/<change>/A-<change>.png`. The design round's prototype is archived as branch `archive/design/docket-euh.1-controls` (commit 3e82dcbf), with its report at `builds/docket-euh.1/report.md`. Port its working logic into real shared controls; leave the prototype's shortcuts behind.
- `crates/docket-window/src/kit.rs` (`face` today draws every control as one 32 px box), and screens that draw their own copies of these controls.
- Mockup `~/.cache/owner-chat/control-mockups/index.html`, and its "Every control" sheet for each kind and state.


## Tickets
docket-euh.1

## Skills
- `tdd` at the kit seam: each kind (button, primary button, dropdown, form dropdown, tab, icon, result) and state (rest, hover, pressed, focus, unavailable, busy) draws as specified. Hover, press and focus move nothing else (check 5). Results such as Approved are flat and can't be focused.
- Contrast (decision 17, check 6) for the default, a light and a low-contrast theme, as a test over the palette.
- `codebase-design` for the shared control API; `ux-critique` on the captures; `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- The owner picked A: build as drawn (docket-q-db38132a1c6b5ce6). Match the pictures; any difference you can't avoid needs a question first.
- Only the look changes. Which buttons each screen has, their words, links, Hide tickets and layout stay as they are; later docket-euh tickets change those.
- Approve stays filled in this ticket.


## Scope and boundaries
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`. Create new files with the write tool, then change them with the edit tool. If a cargo build's sccache clients sit at zero CPU with no rustc child for 10 minutes, stop only your own command by PID and rerun it with `RUSTC_WRAPPER=` in its environment.
- Captures only in a private headless Sway with made-up data, never the owner's real window.
- Running siblings, which touch screens this changes: docket-n0r.10 (settings screen, merge round), docket-n0r.16 (install setting, #642), docket-n0r.8 (custom steps), docket-n0r.7 and docket-n0r.9 (settings, open PRs), docket-boo.2. Expect merge rounds. Draw through the shared controls so their new screens pick up the look.


## Browser checks
None.


## Design
docket-euh.1 docket-q-db38132a1c6b5ce6 23f2586c30b0fb25dc01cf9144294e47cbe98b4db91c507c11c7835d2a0615d8 A: build as drawn


## Done when
- The tests above pass and were seen failing first.
- Before and after captures for all eight changes, at the same widths, theme and data as the picked pictures: list-1600, graph-1600, backlog-1600, review-1600, settings-1600, results-1600, list-800-dark, greyscale-1600. Compare each after with the picked A picture pixel for pixel, and name every difference. Write the PNGs and `manifest.json` (change names `docket-euh.1/<change>`) to the main checkout's `~/dev/utils/docket/builds/docket-euh.1/evidence/`. Put a `Captured: <base> <head>` line, with full commits, in the report.
- Final gate, recorded from the main checkout: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-euh.1 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with `## Review notes` and `## Try it`. Send `[docket-euh.1 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-euh.1 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-euh.1-controls. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

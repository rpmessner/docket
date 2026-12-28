# Brief: docket-n0r.8

## This build
- Ticket: docket-n0r.8
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.8-custom-steps on feat/docket-n0r.8-custom-steps
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.8-custom-steps
- Base: 0d061683ebaf2460c65cac62e08e16584f37658c
- Report: ~/dev/utils/docket/builds/docket-n0r.8/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-n0r.8: let the owner add their own steps to a project's path on the settings screen, and show each step's result on the ticket, built exactly as the picked design "A: build as drawn".


## Read first
- `AGENTS.md`; `docket show docket-n0r.8` and `docket show docket-n0r` in `~/dev/utils/docket`.
- The picked design: `builds/docket-n0r.8/report.md` and `builds/docket-n0r.8/evidence/design-pack.md` in the main checkout, and the pictures under `design_options["A: build as drawn"]` in `docket question show docket-q-68bbbf8f27fa014b --json`: no-steps-1600, add-step-1600, invalid-field-1600, step-results-1600, install-instructions-1600. Match them pixel for pixel; the owner is picky about crops and alignment.
- Spec `docs/specs/project-settings.md` (decisions 13, 14 and 16) and design pack `docs/specs/project-settings.design.md`.
- `builds/docket-n0r.2/report*.md`: custom steps already exist in the stored format and the preview (an added step is stricter; a removed or changed step is looser), but nothing adds one yet.
- The settings screen `crates/docket-window/src/view/picker/settings/` and the ticket drawer (`drawer.rs`).


## Tickets
docket-n0r.8

## Skills
- `tdd` at the settings view-model and store seams: add, edit and remove a step in the draft; field validation (a name, a command, and a time limit that is a whole number greater than 0) with the typed values kept; Use this returns to the template; Preview and save writes through the existing store and preview. Then the result record: passed, failed and ran out of time, each with its words, newest first, earlier attempts labelled.
- The install replacement: until a replacement is saved, Install reads "Written in the project's instructions". After saving, the Install choice from docket-n0r.16 controls when that one step runs. Test that the replacement is never scheduled twice.
- `codebase-design` for where step running and result recording live; `ux-critique` on the captures against the picked pictures; `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Built as drawn. Steps sit in the existing path (Before the pull request, After the merge); no new screen, no tabs.
- Before the pull request: a failed step stops the pull request from opening and sends the build back for a fix. After the merge: a failed step leaves the merge in place, the ticket stays open, and docket tells the owner.
- Docket's own stages and release targets stay as they are.
- If running steps needs a change in the skills repo (dispatch, closeout), stop and ask with `hc send`; don't change that repo.


## Scope and boundaries
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`. Write files with the edit tool only. If a cargo build's sccache clients sit at zero CPU with no rustc child for 10 minutes, stop only your own command by PID and rerun it with `RUSTC_WRAPPER=` in its environment.
- Running siblings: docket-n0r.16 (the install choice on the same screen: build on its row, don't redo it; if it hasn't merged when you start, ask me), docket-nwi.63, docket-nwi.64, docket-geg, and docket-n0r.7 and docket-n0r.9 (merge rounds on settings and the ticket page).
- Captures: made-up data in a private headless Sway, never the owner's real window. Same widths, theme and data as the design pictures.


## Browser checks
None.


## Design
docket-n0r.8 docket-q-68bbbf8f27fa014b 6380d91fa9ab0fb3a719772cc5ea8ace6f55ceaf81d1281a4c30ab0640ccbb32 A: build as drawn


## Done when
- The tests above pass and were seen failing first.
- `builds/docket-n0r.8/evidence/` (in this worktree) holds before/after PNGs for each change in the picked option, captured at the final base and head, with `manifest.json` per the `pr` skill.
- Final gate, recorded from the main checkout: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.8 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with try-it steps for the owner on a scratch project (add a step, start a ticket, see its result; make it fail and see what you are told), the captures compared with the picked pictures, and `## Review notes`. Send `[docket-n0r.8 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n0r.8 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-n0r.8-custom-steps. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

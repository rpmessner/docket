# Brief: docket-n0r.10

## This build
- Ticket: docket-n0r.10
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.10-move-projects on feat/docket-n0r.10-move-projects
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.10-move-projects
- Base: 3b2a074c235abd938ca3ba306c6e18086bc645a3
- Report: ~/dev/utils/docket/builds/docket-n0r.10/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-n0r.10: the owner moves projects from types to settings one at a time, seeing before and after for each, with nothing switching until they confirm. Build exactly as the picked design "A: build as drawn".


## This round
Skills PR 407 (sk-04s.9) merged at 71500a8b53f024e6266d5714a2fd179336443508. Dispatch close-out now reads Try it and design from project settings, through the installed skills link (the skills checkout at main). Close acceptance check 11 (`docs/specs/project-settings.md` line 201) as far as it can be checked without the owner's window:

- On scratch projects only, never the owner's registry or real projects, show that after a move the skills reader gets the moved project's settings, not the old type. Use `~/dev/utils/skills/skills/dispatch/scripts/` at that commit, the same readers close-out calls. Show that it changes when a setting changes, and that "What will happen" in the window says the same thing.
- Cover one project on Try it `never` and one with design required, before and after the move.
- If 407 needs a different field name or shape than this branch writes, fix it on our side and say so. If it can't be fixed here, stop and ask.
- The owner's own end-to-end check (a real project, a real ticket) stays for after merge. Say so in the report as not verified.

Rerun the final gate after any code change (same three commands). Report as report-r3.md and send `[docket-n0r.10 report] PATH`.

## Read first
- `AGENTS.md`; `docket show docket-n0r.10` (including its notes) and `docket show docket-n0r` in `~/dev/utils/docket`.
- The picked design: `builds/docket-n0r.10/report.md` and `builds/docket-n0r.10/evidence/design-pack.md` in the main checkout, and the pictures under `design_options["A: build as drawn"]` in `docket question show docket-q-dbdbb52ed3bcb9df --json`: not-moved, before-after, difference, unreadable-type, moved-return, moved-last (captured at 1200 px). Match them pixel for pixel.
- Spec `docs/specs/project-settings.md` (decisions 2, 47, 48, 49; acceptance checks 1 and 11) and design pack `docs/specs/project-settings.design.md`.
- `builds/docket-n0r.3/report*.md`: the follows marker (`<data>/settings/projects/<project>/follows`, `Store::follows()`) that confirming writes.
- The ticket notes: `docket repo rules` and `docket pull show` must read the followed settings document after a move, not the type's policy.


## Tickets
docket-n0r.10

## Skills
- `tdd`: the comparison (same answers → Confirm offered; any difference → no Confirm, each difference named); an unreadable type moves as Production and says so; extra protected folders move with the project; runner or coordinator shown; Confirm writes the follows marker for that project only; Return to type removes it until the last project moves; after the last move, no type button and no banner; new projects start from Production.
- After a move, `repo rules` and `pull show` read the followed document (spec acceptance checks 1 and 11, for every tracked project).
- `codebase-design`, `ux-critique` on the captures against the picked pictures, `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Built as drawn. Confirm move does one thing. Nothing switches without the owner's confirm; running builds finish under their current rules.
- If the move needs a change in the skills repo, stop and ask with `hc send`.


## Scope and boundaries
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`. Create new files with the write tool, then change them with the edit tool. If a cargo build's sccache clients sit at zero CPU with no rustc child for 10 minutes, stop only your own command by PID and rerun it with `RUSTC_WRAPPER=` in its environment.
- Never run the move against the owner's real projects; use scratch projects with made-up data in a private headless Sway, never the owner's real window.


## Browser checks
None.


## Design
docket-n0r.10 docket-q-dbdbb52ed3bcb9df 6d8b5fe7f5ad4bf76146eb481b898b13b614770273a684ed64e3fd9ab21c7666 A: build as drawn

## Done when
- The tests above pass and were seen failing first.
- `builds/docket-n0r.10/evidence/` (in this worktree) holds before/after PNGs for each change in the picked option, captured at the final base and head, with `manifest.json` per the `pr` skill.
- Final gate, recorded from the main checkout: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.10 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with try-it steps for the owner on a scratch project, the captures compared with the picked pictures, and `## Review notes`. Send `[docket-n0r.10 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n0r.10 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-n0r.10-move-projects. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

# Brief: docket-n0r.10

## This build
- Ticket: docket-n0r.10
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.10-move-projects on feat/docket-n0r.10-move-projects
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.10-move-projects
- Base: 3b2a074c235abd938ca3ba306c6e18086bc645a3
- Report: ~/dev/utils/docket/builds/docket-n0r.10/report-r4.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-n0r.10: the owner moves projects from types to settings one at a time, seeing before and after for each, with nothing switching until they confirm. Build exactly as the picked design "A: build as drawn".


## This round
Merge main into this branch. #631 (docket-n0r.6, settings history) and #634 (boo.1) merged since your base 3b2a074c. Publishing conflicted in:
- `crates/docket-core/src/pull/receipt/store.rs`
- `crates/docket-core/src/settings/store.rs`
- `crates/docket-window/src/view/picker/settings.rs`
- `crates/docket-window/src/view/picker/settings/draw.rs`

I aborted that merge; your worktree is at f1ad513c. Run `git fetch origin && git merge origin/main` and resolve, keeping both: the settings history from #631, and your move, compare and return paths. A move and a Return to type should appear in the history if #631's history records settings edits. If you can't tell whether it should, ask.

Then:
- Rerun the focused tests (CLI receipt, move storage, project window) and the acceptance 11 replay.
- Recapture all six states at the new base and head, and compare them pixel for pixel with the picked pictures again. Write the PNGs and `manifest.json` to the main checkout's `~/dev/utils/docket/builds/docket-n0r.10/evidence/`, replacing what's there. Publish reads them from there.
- Rerun the final gate (same three commands).
- Report as report-r4.md, with a `Captured: <base> <head>` line using full commits, and send `[docket-n0r.10 report] PATH`.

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

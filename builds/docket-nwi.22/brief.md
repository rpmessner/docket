# Brief: docket-nwi.22

## This build
- Ticket: docket-nwi.22
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.22-live-week on docs/docket-nwi.22-live-week
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.22-live-week
- Base: 0d061683ebaf2460c65cac62e08e16584f37658c
- Report: ~/dev/utils/docket/builds/docket-nwi.22/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-nwi.22 (D14): the live-week check of build slots. Using the wait history alone, report each project's slot-wait median and p90 (target: p90 under 10 minutes) and its Go → start p90, compared with the baselines docket 13.2 h, skills 2.9 h, dotfiles 1.4 h. Cover the week from #456's merge on 2026-12-20 to 2026-12-27. Update the README for build slots, because this is the epic's last ticket.


## Read first
- `AGENTS.md`; `docket show docket-nwi.22` and `docket show docket-nwi` (the epic) in `~/dev/utils/docket`.
- The spec `docs/specs/build-slots.md`, especially the Replay and Live week acceptance lines, and the pack `docs/specs/build-slots.design.md`.
- D13, the slot-wait report from the history (docket-nwi.21, closed): find the command it shipped (`docket slot --help`) and use it rather than rebuilding it.


## Tickets
docket-nwi.22

## Skills
- Analysis plus documentation: there is no new behaviour to test-drive. If D13's report turns out wrong or missing a figure, stop and ask with `hc send` before changing code; a fix would go through `tdd`.
- `verify-before-claiming` for every figure: give the exact command and its output.
- `writing-for-people` for the README.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Spec approved in docket-q-ed41066d8bd1d891; breakdown in docket-q-d61778452a6aff67.
- Read the history from the installed docket and the real records. Change no slot records, holds, grants or limits.
- The acceptance step "the owner sets the project order in the window and sees the Go queue reorder" is the owner's to try. Write exact try-it steps in the report: what to open, what to do and what they should see. Don't drive the owner's window.


## Scope and boundaries
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`. Write files with the edit tool only. If a cargo build's sccache clients sit at zero CPU with no rustc child for 10 minutes, stop only your own command by PID and rerun it with `RUSTC_WRAPPER=` in its environment.
- Running siblings: none. Open PRs touch settings, ticket rules and Home state (docket-n0r.6, docket-n0r.7, docket-n0r.9, docket-boo.1).
- Save the week's results as a note under `notes/` (dated 2026-12-27) and link it from the README section; no work-machine names or paths.
- If a project misses its target, say so plainly with the figures, and propose a follow-up for the coordinator to file. Don't file it yourself.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The note contains, for each project, the slot-wait median and p90 and the Go → start p90 against the baselines, each with the command that produced it.
- The README has a build-slots section that says what a reader needs to know now.
- Final gate, recorded from the main checkout: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.22 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the figures, the owner's try-it steps for the project order, any proposed follow-ups and `## Review notes`. Send `[docket-nwi.22 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.22 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.22-live-week. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

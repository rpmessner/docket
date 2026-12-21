# Brief: docket-nwi.27

## This build
- Ticket: docket-nwi.27
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/idleslot on fix/docket-nwi.27-idle-launch-slot
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): idleslot
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-nwi.27/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Fix docket-nwi.27: a build seen idle at startup whose same turn then reports working must not lose its slot to another ticket: granted plus running never exceeds the build limit, even with two concurrent capacity readers. nwi.15's red test fails on the tip and passes with the fix.


## Read first
- `AGENTS.md`; `docket show docket-nwi.27` in `~/dev/utils/docket`; `docs/specs/build-slots.md` and its design pack (the slot state table); docket-nwi.23 and .24's reports under builds/ (idle-launch accounting) and nwi.25's (#430, the self-fix rule, a similar fix); nwi.15's evidence under builds/docket-nwi.15/ (report-r2.md and the red test patch; the coordinator sends you its path if it isn't there yet).


## Tickets
docket-nwi.27

## Skills
- `tdd`: nwi.15's red test first, unchanged except removing #[ignore].
- `principles` state-machine-skeleton: fix it in the slot machine's table and pure step (docket-fsm), not with a special case in the reader.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- Keep ranking, grant kinds and nwi.25's rule unchanged; all 34+ existing slot tests must still pass.
- The cached origin ref is current at launch; builds can't fetch. The coordinator sends 'tip moved' when it changes. Don't ask. Gate: scripts/gate.sh. Write report.md with RED, GREEN and the gate and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.27 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-nwi.27 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.27 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/idleslot. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

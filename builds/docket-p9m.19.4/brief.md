# Brief: docket-p9m.19.4

## This build
- Ticket: docket-p9m.19.4
- Coordinator: Herdr terminal t4d6
- Worktree: ~/dev/utils/docket-p9m.19.4 on feat/docket-p9m.19.4-score-week
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): scoreweek
- Base: 40833877aa09603d4933ec455ff2bb578aa23583
- Report: ~/dev/utils/docket/builds/docket-p9m.19.4/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Build docket-p9m.19.4 (slice E of the collision spec), part one: the score-only week's setup and its report. Make sure collision scoring (docket-p9m.19.1, merged as #467) is recording for docket, skills and dotfiles; build the report that, for a chosen window, gives every measure on the ticket per project, marking missing data rather than zero; run it now on the data so far as a dry run. The week itself runs after this build ends: write down the start time and exact command, and I'll run the real report at week's end.


## Read first
- `AGENTS.md`; `docket show docket-p9m.19.4` and parent docket-p9m.19 in `~/dev/utils/docket`.
- `docs/specs/collision.md`, its design pack, and `builds/docket-p9m.19/report.md` (slice E).
- `builds/docket-p9m.19.1/report.md` and `report-r2.md`: what the wait history records.


## Tickets
docket-p9m.19.4

## Skills
- `tdd` for the report's measures on fixture history, including missing-data cases.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- Observation only: grants, rank and merge policy don't change. If scoring needs switching on, it's a machine-local setting for these three projects; say exactly what you set and how to undo it. If it would need anything beyond docket's own records and settings, ask me first.
- Every ticket measure is required: raw send-backs and distinct PRs, landed PRs, send-backs per 100 landed PRs, tip-merge share, hypothetical waits, idle capacity with other eligible work, unknowns and misses, the conflict audit against start-time verdicts, and a sampled check of predicted waits against trial merges. If one can't be computed from what's recorded, say what's missing rather than inventing it.
- The report records the scoring rule and merge policy version for its window, so a mid-week change splits the window rather than mixing periods.
- Nothing a user sees changes. The cached origin ref is current at launch; builds can't fetch. Gate: scripts/gate.sh through closeout gate with --gate-timeout 5400 and outer timeout 6000. Write report.md (setup, start time, the week-end command, dry-run output, RED/GREEN, gate) and send me its path.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.19.4 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-p9m.19.4 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.19.4 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-p9m.19.4. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

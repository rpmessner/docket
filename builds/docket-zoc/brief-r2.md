# Brief: docket-zoc

## This build
- Ticket: docket-zoc
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-zoc-github-audit on docs/docket-zoc-github-audit
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-zoc-github-audit
- Base: a0fdd6b78106f539a00a046c524a0118d2c5c1b9
- Report: ~/dev/utils/docket/builds/docket-zoc/report-r2.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
A ranked, measured list of what each unpinned docket project costs on GitHub: API calls (GraphQL and REST) and GitHub Actions. For each heavy one, a proposed fix ticket. Find what used up the account's GraphQL allowance on 2026-12-25.


## This round
The coordinator took the measurements your shell couldn't (its `gh` is logged in). Put them in the note, replace the matching "not measured" cells, and update the ranking and proposed tickets where they change. Keep everything else.

Measured 2026-12-25 by the coordinator, REST only:
- GraphQL points used (`gh api rate_limit`, `.resources.graphql.used`): 2,034 at 17:57:19 UTC, 2,058 at 17:58:14 UTC. That is 24 points in 55 seconds, about 26 a minute or ~1,570 an hour. Reset 18:05:06 UTC.
- Docket window processes running at that time: exactly 1 (`pgrep -fa 'docket ui'`). Coordinators and build sessions on this machine also share the account; their share is not separated.
- GitHub Actions runs created since 2026-11-25 (`actions/runs?created=>=2026-11-25`): ui-o-matic 0 runs; we_go_next_dev 31 runs (pull_request 18, push 13). Minutes: not measured.

So: one window alone keeps a steady ~1,500 points an hour, which leaves little headroom for bursts from coordinators and `gh`. Ticket 4 (share one reader across windows) is not what made today's refusals, since only one window ran. Ticket 5 (ui-o-matic double CI) has no runs in 30 days: drop it or mark it low. Ticket 6 is done by these numbers: drop it, or keep only the minutes measurement.


## Read first
- `AGENTS.md`; `docket show docket-zoc`, `docket show docket-jy1`, `docket show docket-x44` and `docket show docket-nwi.62` in `~/dev/utils/docket`.
- Which projects are registered and which are pinned: docket's project list (`docket --help`, the window config) in the main checkout.
- Callers to account for: the docket window's pull request refresh (`crates/docket-window/src/pulls/refresh.rs`, `PERIOD`), its other forge reads, `docket pull show`, `docket ready --go` / `go-state.py` and the other dispatch scripts in `~/dev/utils/skills/skills/dispatch/scripts/`, hooks that call `gh`, and each project's `.github/workflows/`.
- `research` skill for how to write the findings note.


## Tickets
docket-zoc

## Skills
- No code changes. `verify-before-claiming` for every number: say how it was measured, or "not measured".
- Measure GraphQL use by reading code paths and counting calls per refresh (queries × repos × period), and by one short `gh api rate_limit` before/after sample if REST still answers. Actions: `gh api repos/<owner>/<repo>/actions/runs` (REST, paged sparingly) for the last 30 days: runs and minutes per workflow and trigger.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Read-only: change no workflow, setting, polling period or code. Fixes go in proposed tickets.
- Spend little quota: REST only for measurement, few calls, stop at once if REST is refused too, and say so.
- Nothing from work_mac, and no work project names: docket is public. Describe any non-public project generically.
- Don't file tickets yourself: list each proposed ticket (title, For you, How to check, the evidence) in the report; the coordinator files them.


## Scope and boundaries
In: a findings note at `docs/research/github-usage-2026-12-25.md` on your branch, and the report.
Out: any code, workflow or config change; pinned projects except as a baseline; work_mac.
Running siblings: none building. PR #600 (docket-ism) is open, and docket-n0r.1's PR opens soon.


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- The note and report carry these numbers with their source and time, and the ranking and proposed tickets reflect them.
- Rerun the same final gate: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-zoc --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Write `report-r2.md` and send `[docket-zoc report] PATH`. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-zoc --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-zoc-github-audit. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

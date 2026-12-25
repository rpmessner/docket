# Brief: docket-zoc

## This build
- Ticket: docket-zoc
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-zoc-github-audit on docs/docket-zoc-github-audit
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-zoc-github-audit
- Base: a0fdd6b78106f539a00a046c524a0118d2c5c1b9
- Report: ~/dev/utils/docket/builds/docket-zoc/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
A ranked, measured list of what each unpinned docket project costs on GitHub: API calls (GraphQL and REST) and GitHub Actions. For each heavy one, a proposed fix ticket. Find what used up the account's GraphQL allowance on 2026-12-25.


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
- The note names every unpinned project with measured GraphQL and REST use per hour where measurable, and Actions runs and minutes for the last 30 days, ranked, with heavy ones and why. Anything not measured is listed as not measured. It also gives the most likely explanation for GraphQL refusing while `rate_limit` showed points left, with evidence, or says unknown.
- Final gates, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-zoc --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the ranked table, the proposed tickets, quota spent by the audit, and `## Review notes`. Send `[docket-zoc report] PATH` to the coordinator. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-zoc --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-zoc-github-audit. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

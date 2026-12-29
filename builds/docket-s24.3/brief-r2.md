# Brief: docket-s24.3

## This build
- Ticket: docket-s24.3
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-s24.3-cheap-list on feat/docket-s24.3-cheap-list
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-s24.3-cheap-list
- Base: a0fdd6b78106f539a00a046c524a0118d2c5c1b9
- Report: ~/dev/utils/docket/builds/docket-s24.3/report-r2.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Each pull request list read costs fewer GitHub points: check results and file lists are fetched only for pull requests whose head changed since the last read. The rows the Pull requests screen shows, and every pickup and merge check, stay the same.


## This round
One finding; the rest of the design is accepted.

**Empty check lists make reads cost more, not less, in every project here.** An empty or null check list counts as unfinished and is refetched on every read. The docket-zoc audit found that none of the owner's GitHub projects (docket, skills, dotfiles, form-engine, foreman) has a workflow, so every open pull request has an empty check list forever. Each read becomes one list plus one `pr view` per open pull request, every minute: more GraphQL calls than today's single list.

Fix: an empty check list stops being refetched once it has stayed empty for the same head across a settle time (for example two reads, or 5 minutes since the head was first seen, whichever you can justify; name the rule). A head change, or checks appearing, refetches as now. Pending (non-empty, unfinished) checks keep refetching as now.

Tests:
- A pull request with no checks, same head: refetched until the settle rule is met, then only the cheap list.
- A pull request whose CI registers late (empty, then pending, then finished) still updates.
- Head change after settling refetches.

Also: say in the report how many GraphQL requests one read makes for a repo with N open pull requests and no CI, before and after, so the PR states it.


## Read first
- `AGENTS.md`; `docket show docket-s24.3` and `docket show docket-s24` in `~/dev/utils/docket`.
- The audit: `git show origin/docs/docket-zoc-github-audit:notes/2026-12-25-research-github-usage.md` (PR #603).
- `crates/docket-window/src/pulls/forge.rs` (the `gh pr list --limit 1000 --json …statusCheckRollup,files…` query) and the listing cache in `pulls.rs`; every reader of `statusCheckRollup` and `files` (collision roster, Approve, checks column, merge checks).


## Tickets
docket-s24.3

## Skills
- `tdd`: with a stub `gh`, a second read with unchanged heads asks only for the cheap fields; a changed head refetches that pull request's checks and files; rows are identical to today's for both.
- Checks can change without a head change (CI finishing). Make sure check results still update, for example by refetching checks for pull requests whose checks are pending, and test it.
- Measure: points per read with one open pull request, before and after, from GraphQL cost (the query's `rateLimit { cost }` or `rate_limit` before and after, REST). Put both in the report; if you can't reach GitHub from your shell, say so and give the query sizes instead.
- `verify-before-claiming` before the report.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- A stale check result is worse than a few extra points: when in doubt, refetch.
- No change to how often reads happen (docket-s24.2) or refusal logging (docket-s24.1).


## Scope and boundaries
In: `crates/docket-window/src/pulls/forge.rs`, the listing cache, tests.
Out: refresh schedule, the screen's look, the CLI, skills scripts.
Running siblings: docket-s24.1 (refusal log, in `pulls/throttle.rs`, `pulls/forge.rs` error paths and the CLI) and docket-s24.2 (refresh schedule in `pulls.rs` and `pulls/refresh.rs`). Keep to the query and cache; publish merges the base. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- The tests above and the existing ones pass.
- Rerun the same final gate: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-s24.3 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Write `report-r2.md` and send `[docket-s24.3 report] PATH`. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-s24.3 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-s24.3-cheap-list. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

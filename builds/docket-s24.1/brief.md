# Brief: docket-s24.1

## This build
- Ticket: docket-s24.1
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-s24.1-refusal-log on feat/docket-s24.1-refusal-log
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-s24.1-refusal-log
- Base: a0fdd6b78106f539a00a046c524a0118d2c5c1b9
- Report: ~/dev/utils/docket/builds/docket-s24.1/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
When GitHub refuses docket a read, one log line records why: GitHub's exact message, any `retry-after` header, and a `rate_limit` snapshot (GraphQL and core: used, remaining, reset). The next refusal is explained, not guessed.


## Read first
- `AGENTS.md`; `docket show docket-s24.1` and `docket show docket-s24` in `~/dev/utils/docket`.
- The audit: `notes/2026-12-25-research-github-usage.md` on branch `docs/docket-zoc-github-audit` (PR #603; `git show origin/docs/docket-zoc-github-audit:notes/2026-12-25-research-github-usage.md`).
- `crates/docket-window/src/pulls/throttle.rs`, its callers in `pulls.rs` and `pulls/forge.rs`, and the CLI's pull request reads (`crates/docket-cli/src/pull.rs`, `read_live`).
- Where the window and CLI already log (find the existing log file and format; reuse it).


## Tickets
docket-s24.1

## Skills
- `tdd` at the refusal handler: a test double `gh` answering "API rate limit already exceeded" (and a secondary-limit answer with `retry-after`) produces the line with message, `retry-after` and snapshot. Throttle tests stay green.
- `verify-before-claiming` before the report.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- The snapshot costs one REST call (`gh api rate_limit`) per refusal, never per read, and at most once per backoff window.
- No change to backoff timings or to what the Pull requests screen shows (docket-jy1, docket-x44).
- The line holds no token or secret.


## Scope and boundaries
In: the refusal handling in the window and CLI, the log line, tests.
Out: refresh schedule, fields read, the screen's look, skills scripts.
Running sibling: docket-s24.2 (stop reading pull requests for repos nobody is looking at) in `crates/docket-window/src/pulls.rs` and `pulls/refresh.rs`. Keep your edits there small; publish merges the base. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The tests above pass.
- Final gates, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-s24.1 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with where the line is written, an example line, test names and `## Review notes`. Send `[docket-s24.1 report] PATH` to the coordinator. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-s24.1 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-s24.1-refusal-log. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

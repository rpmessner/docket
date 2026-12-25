# Brief: docket-nwi.62

## This build
- Ticket: docket-nwi.62
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.62-unknown-pr-read on fix/docket-nwi.62-unknown-pr-read
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.62-unknown-pr-read
- Base: 159a86c5609b70ca50185aaffa87a4ee464163af
- Report: ~/dev/utils/docket/builds/docket-nwi.62/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
When docket cannot read GitHub (rate limit, offline, any refused pull request read), a Go ticket whose pull request is open no longer reads `unclaimed`, and no `[dispatch] recheck: unclaimed` wake names it. Its pickup reads `in_review` when docket has other evidence of the open pull request, or an explicit unknown state, never `unclaimed`. With GitHub reads working, nothing changes.


## Read first
- `AGENTS.md`; `docket show docket-nwi.62`, `docket show docket-jy1` and `docket show docket-x44` in `~/dev/utils/docket`.
- `crates/docket-core/src/pickup.rs` (the `Pickup` table and how `InReview` / `Unclaimed` are chosen), `crates/docket-core/src/stalled.rs`, and where the pull request read feeds pickup. The wake path that sends recheck lines: `crates/docket-window/src/wake.rs`, `crates/docket-window/src/go/pickup.rs`.
- `crates/docket-core/src/consumer_contract.json`: pickup values are a contract with the skills scripts (go-state.py). Adding a new value means updating the contract and naming it in the report so the coordinator can update the skills side.
- Skills `dispatch/go-queue.md` → pickups, for what each value makes the coordinator do.


## Tickets
docket-nwi.62

## Skills
- `tdd` at the pickup decision: red tests for (a) a Go ticket at stage merge-approval with a recorded open pull request and a failed forge read reading not-unclaimed; (b) the same with a working read reading `in_review`; (c) a ticket with no pull request and a failed read still reading as today.
- A wake test: no recheck wake for a ticket whose pickup is unknown because of a failed read.
- `diagnosing-bugs` first: reproduce how docket-ism (stage merge-approval, PR #600 open) came to read `unclaimed` while GraphQL answered "API rate limit already exceeded"; fix that cause, not a guess. `verify-before-claiming` before the report.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Prefer local evidence (stage, recorded pull request URL, build record) over the forge when the forge read fails. A failed read is unknown, never empty.
- Do not start, retry or back off GitHub requests here; rate-limit display belongs to docket-jy1 and docket-x44.
- If a new pickup value is needed and you can avoid it by using `in_review` from local evidence, avoid it. If you can't, stop and ask the coordinator before changing the contract.


## Scope and boundaries
In: `crates/docket-core/src/pickup.rs`, `stalled.rs`, the pull request read that feeds them, `crates/docket-window/src/wake.rs` and `go/pickup.rs` only where they act on the pickup, and their tests.
Out: the window's look, the Pull requests screen, skills repo scripts, GitHub request pacing.
Running siblings: none. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The red tests above pass.
- Final gates, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.62 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the cause found, red and green test names, whether the contract changed, the fix in one paragraph, and `## Review notes`. Send `[docket-nwi.62 report] PATH` to the coordinator. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.62 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.62-unknown-pr-read. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

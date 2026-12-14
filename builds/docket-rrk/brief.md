# Brief: docket-rrk

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-editwarn on feat/docket-rrk-ticket-edit-warning. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-rrk --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-rrk question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-rrk/report.md, not inside this worktree. Then run `hc send t1fx "[docket-rrk report] /home/rpmessner/dev/utils/docket/builds/docket-rrk/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Ticket edits the owner makes in the window no longer sit unnoticed: `docket check` warns about a ticket file in the main checkout that has been changed and left uncommitted for more than a day, and the coordinator's routine says to publish such edits in a records pull request.


## Read first
- `AGENTS.md`, `tickets/docket-rrk.md` and `tickets/docket-u0k.md` (the owner's decision) in this worktree.
- `crates/docket-core/src/check.rs` (`Report`, `check`, `check_all`, `check_claims`, how warnings are built today, for example the stale Go mark warnings) and `crates/docket-cli/src/check.rs`.
- How core reads git state without a network or async dependency: look at how the Timeline computes idle ages (it compares working bytes with HEAD and reads `git log` over `tickets/*.md`; `/home/rpmessner/dev/utils/docket/builds/docket-4bo.2/report.md` names the functions, written at an earlier commit: confirm at your base). Reuse that; do not add a second way to ask git.
- `docs/coordinator.md` for where the routine goes.


## Tickets
docket-rrk. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the check seam: a scratch repo with (a) a ticket file modified and older than a day, (b) modified just now, (c) untracked new ticket older than a day, (d) clean. Assert the warnings in the JSON report. Time must be injectable or derived from file times the test sets; no sleeping.
- `principles` (do not over-abstract).

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 1904e49e6443b505d673bfee2fac018b889a998f: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Owner decision docket-q-2b2fe57af7d787e2, option A: the coordinator publishes window ticket edits in a records pull request; `docket check` warns on old ones.
- It is a warning, never an error: `valid` stays true and the exit code does not change.
- "Old" means the file's uncommitted change is more than 24 hours old, judged by the file's modification time against now. One warning per ticket, naming the ticket id and how long, worded like the existing warnings and ending with what to do (publish it in a records pull request).
- Only the main checkout's `tickets/` is examined, also when check runs from a linked worktree. Decide and state what an untracked new ticket file older than a day does (recommendation: the same warning, since it is also an unpublished record).
- No new dependency. Core stays free of terminal, window, async, database and network dependencies.
- The routine text in `docs/coordinator.md`: at every wake, run `docket check`; for each such warning, publish the ticket files in a small records pull request into the integration branch; never commit to `main`.


## Scope and boundaries
- Allowed: `crates/docket-core`, `crates/docket-cli`, `docs/coordinator.md`, `docs/specs/docket.md` (a new decision, use number 47; the coordinator renumbers at integration), `README.md` if check's warnings are listed there. Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Functions stay under the lint's 100 lines. Commit hooks must pass; never `--no-verify`.
- Check runs in commit hooks on every commit in several repos: it must stay fast. Measure `docket check` on this repo before and after and report both.
- Tests use scratch repos and never the real user config.
- Sibling builds running now: docket-launcher (CLI command table, README), docket-busytest (docs/coordinator.md, one line), docket-macsetup, docket-farview. Expect a small merge in `docs/coordinator.md`.
- The ticket files in this worktree are already the right version. Do not copy ticket files from anywhere else.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-rrk devserve up`; otherwise use the launch owner docket-editwarn. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-rrk/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- The four scratch cases above behave as decided, in tests; the warning appears in `docket check --json` under `warnings` and `valid` stays true.
- `docket check` timing on this repo before and after, in the report.
- `docs/coordinator.md` has the routine; the spec has the decision.
- `RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

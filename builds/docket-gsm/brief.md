# Brief: docket-gsm

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-ghtiming on fix/docket-gsm-gh-timing-test. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-gsm --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-gsm question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-gsm/report.md, not inside this worktree. Then run `hc send t1fx "[docket-gsm report] /home/rpmessner/dev/utils/docket/builds/docket-gsm/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
The window test `pulls::tests::gh_failures_are_bounded_and_redacted` stops depending on wall-clock time. Seen twice on 2026-12-14 under heavy load: at `pulls/tests.rs:338` it got `GitHub timed out` where it expects `Sign in with gh auth login`, because its fixture has 300 ms to answer. A test that fails when the machine is busy makes every gate on this shared desktop untrustworthy.


## Read first
- `AGENTS.md`; `tickets/docket-gsm.md` in this worktree.
- `crates/docket-window/src/pulls/` (the gh runner, its deadline, and `tests.rs`).


## Tickets
docket-gsm. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `diagnosing-bugs`: reproduce first without loading the machine, for example by shrinking the budget or delaying the fixture in a scratch run, and show the same wrong message.
- Then make the deadline or clock injectable at the existing seam so the test decides what "timed out" means.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against ef4412100a67f01591d664a8adebcd3f123a2ff4: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Fix the test's dependence on time; do not just raise the number.
- The production timeout behaviour and its messages stay as they are. If you find the production code can report "timed out" for a sign-in failure under load, that is a real bug: say so and fix it within this ticket if it is small, otherwise report it.
- Look for the same pattern in the neighbouring tests of that file and fix those that share the fixture; list any others you see elsewhere in the report without fixing them.


## Scope and boundaries
- Allowed: `crates/docket-window/src/pulls/`. Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Functions stay under the lint's 100 lines. No sleeps added to tests.
- Never call the real `gh` or the network from a test.
- Do not load the machine to reproduce: this is the owner's working desktop and several builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-gsm devserve up`; otherwise use the launch owner docket-ghtiming. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-gsm/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- Reproduced without load, with the output in the report.
- The test passes with the fixture made arbitrarily slow, and still fails if the redaction or the bound is broken.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.
- No `## Try it` for the owner is needed; say so in the report.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

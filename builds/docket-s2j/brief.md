# Brief: docket-s2j

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-limitflicker on fix/docket-s2j-build-limit-flicker. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-s2j --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-s2j question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-s2j/report.md, not inside this worktree. Then run `hc send t1fx "[docket-s2j report] /home/rpmessner/dev/utils/docket/builds/docket-s2j/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
In the window's build limit control, a click on − or + changes the number once. It never shows an older value afterwards, and fast repeated clicks end on the last value clicked.


## Read first
- `AGENTS.md`; the ticket file `tickets/docket-s2j.md` in this worktree (the owner's report, verbatim).
- The build limit control and its write path under `crates/docket-window/src/` (`rg -n 'build.limit|build_limit|BuildLimit' crates`), the model refresh that re-reads capacity from disk, and `docket build-limit` in `crates/docket-cli`.


## Tickets
docket-s2j. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `diagnosing-bugs`: reproduce first, at the rendered or input-test seam, with the same order of events the owner hit (click, refresh arrives before the write lands, write lands). No fix before a failing test shows the old value reappearing.
- `tdd` for the fix. If the control has pending and saved states, make them explicit (house rule: state machine skeleton, `docket-fsm`), not scattered flags.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against ea9ef12f677fba1a61ea8a9ca5c19265b242c379: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- The likely shape (shown value, stale refresh, then the new value) is a guess. Say in the report what the cause really was.
- The number shown after a click is the clicked value until the write is confirmed or fails; a failure shows the saved value and says why. Refreshes that carry an older value do not overwrite a pending click.
- Agents still cannot set the limit; the owner-only rule and the CLI are unchanged.


## Scope and boundaries
- Allowed: the build limit control and its state in `crates/docket-window/src/`, tests. `docs/specs/docket.md` only if behaviour described there changes.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under the lint limit of 100 lines.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window. Captures use made-up data, offscreen.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close: the coordinator does those.
- `crates/docket-cli/src/args/tests.rs` holds a table of every command path and `crates/docket-cli/tests/fixtures/help.txt` the default help: a new or changed command must be added to both.
- Merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-s2j devserve up`; otherwise use the launch owner docket-limitflicker. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-s2j/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- A test that fails on the current code by showing an older value after a click, and passes after.
- The cause stated.
- A `## Try it` block for the owner.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

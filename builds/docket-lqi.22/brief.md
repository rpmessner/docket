# Brief: docket-lqi.22

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-macgreen on fix/docket-lqi.22-mac-tests-green. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-lqi.22 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-lqi.22 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. Do not build it.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-lqi.22/report.md, not inside this worktree. Then run `hc send t1fx "[docket-lqi.22 report] /home/rpmessner/dev/utils/docket/builds/docket-lqi.22/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Get docket's test suites green on the hosted Mac job. Fix or correctly re-scope the tests that still fail on macOS after the headless fixtures and protected reads slices, without weakening what they check on Linux.


## Read first
- `AGENTS.md`; `tickets/docket-lqi.22.md` in this worktree; `docs/platform.md`; `.github/workflows/` (read only: the `tests` job on macos-15 and exactly which commands it runs).
- The latest hosted results for this branch's base: `gh run view 49450523428 --log` (save it to a file under `target/` and search it; do not paste it). At that head: Core 101 pass; Platform 16 pass, 1 fail (`mac_watch::tests::idle_cost`, which fails on most runs and passes on some with identical code); CLI without the window 22 pass, 7 fail, all in `crates/docket-cli/tests/documents.rs`; Window 314 pass, 21 fail.
- Known causes so far (verify each from the log before fixing): the Mac temp folder is a symlink (`/var/folders` vs `/private/var/folders`), so tests comparing a path they built with a path docket printed fail; one test writes a non-UTF-8 file name, which macOS refuses with "Illegal byte sequence"; `idle_cost` asserts on CPU or memory of an idle minute on a shared runner; five `input_tests::wake::*` fail at `crates/docket-window/src/input_tests/wake.rs:141`; the rest of the window failures are unclassified: classify every one.


## Tickets
docket-lqi.22. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `diagnosing-bugs`: the red tests already exist on the hosted Mac. You have no Mac here. Work in the loop: read the hosted log, reason from the code, fix, ask the coordinator to push (`[docket-lqi.22 push]`), read the new hosted run. Batch fixes so each push answers several questions; say what each push is meant to prove.
- For every failure decide which it is: (a) the test's assumption is Linux-only and the product is right: fix the test so it holds on both (canonicalise both sides, pick a file name both systems accept, or gate one case with a reason); (b) the product is wrong on macOS: fix the product in `docket-platform` or behind its boundary and keep the test; (c) it needs a slice not merged yet (list which). Never delete an assertion to get green, and never mark a test ignored without a ticket-worthy reason in the report.
- `idle_cost`: a test that depends on the runner being quiet must not gate anything. Keep the measurement as a reported number (printed, or an opt-in test) and replace the gate with an assertion the runner cannot disturb (for example: no wakeups or no events delivered while nothing changes, counted by the watcher itself). Say what is lost.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against c9bbfff8e974c62c29e4dfab40e69f9b364e1384: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- The Mac job stays non-blocking in this slice; making it required is docket-lqi.20 part 2, after three green runs in a row.
- Linux behaviour and Linux test strength do not change. A fix that canonicalises paths in the product (not just in tests) is a behaviour change: stop and ask first.
- No private data: refer to the owner's Mac only as `work_mac`; nothing from it is needed here.


## Scope and boundaries
- Allowed: tests in `crates/docket-cli/tests/`, `crates/docket-window/src/input_tests/` and unit tests; `crates/docket-platform/src/` for real macOS defects; `docs/platform.md`.
- Protected, do not change: `.github/`, lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. If the workflow itself needs a change (for example to print a metric), write the exact change in the report for the coordinator; do not edit it.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once before each push request. No ticket label on scratch terminals. Never drive, capture or close the owner's own window.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close: ask the coordinator for pushes.
- This branch starts from the protected-reads branch (pull request 171, not merged yet). Merge `origin/feat/docket-dnc.37.3-split-desk` before each push request.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-lqi.22 devserve up`; otherwise use the launch owner docket-macgreen. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-lqi.22/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- Core, Platform, CLI and Window suites pass on the hosted Mac job three runs in a row at the final head, or every remaining failure is listed with its class (c) slice.
- No test asserts on runner load.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0 on Linux.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

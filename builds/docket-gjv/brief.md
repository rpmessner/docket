# Brief: docket-gjv

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-busytest on fix/docket-gjv-text-file-busy. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-gjv --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-gjv question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-gjv/report.md, not inside this worktree. Then run `hc send t1fx "[docket-gjv report] /home/rpmessner/dev/utils/docket/builds/docket-gjv/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
The window test suite passes under default test threads on a loaded machine: `wake::coordinator_controls` (and any test with the same flaw) no longer fails with "Text file busy". The cause is named, not papered over.


## Read first
- `AGENTS.md` and `tickets/docket-gjv.md` in this worktree.
- `crates/docket-window/src/input_tests/wake.rs`: `coordinator_controls` (it writes a stub script into `env::temp_dir()` through `stub(...)` and runs it) and the `stub` and `isolated` helpers in `crates/docket-window/src/input_tests.rs` and `input_tests/wake.rs`. Read every caller of `stub`.
- `docs/coordinator.md`, "Closing out a build", step 2: the `RUST_TEST_THREADS=4` advice this ticket removes.
- `diagnosing-bugs` skill.


## Tickets
docket-gjv. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `diagnosing-bugs`: reproduce first. "Text file busy" (ETXTBSY) on Linux means an executable was run while a file descriptor open for writing on it still existed, typically a script written by one thread and executed while another thread's fork still holds the write descriptor, or two tests writing the same stub path. Establish which with evidence (for example a loop of the test under `stress`-like load with default threads, or many parallel runs), before changing anything.
- `tdd` is not the seam here: the regression check is the reproduction loop passing where it failed. Record the before and after counts.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 1904e49e6443b505d673bfee2fac018b889a998f: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Fix the cause in the test helpers (for example a unique stub path per test, closing and syncing the file before running it, or writing then renaming). Do not add retries or sleeps, and do not serialize the suite.
- No product behaviour changes. If the same write-then-execute pattern exists in product code (not tests), report it; do not change it in this build.
- Remove the `RUST_TEST_THREADS=4` advice from `docs/coordinator.md` only if your evidence shows default threads now pass under load; otherwise say what still fails.


## Scope and boundaries
- Allowed: test code under `crates/`, `docs/coordinator.md`. Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Functions stay under the lint's 100 lines. Commit hooks must pass; never `--no-verify`.
- Tests must not read the real user config or reach live Herdr.
- Other builds are compiling on this machine now (docket-farview, docket-dec42, docket-macsetup): that is useful load, but do not start more than one extra load generator, and stop it when done.
- The ticket file in this worktree is already the right version. Do not copy ticket files from anywhere else.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-gjv devserve up`; otherwise use the launch owner docket-busytest. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-gjv/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- The failure is reproduced on the base commit with a command and a count (N failures in M runs), and the cause is stated with the evidence for it.
- After the fix the same command shows 0 failures in at least as many runs, under default test threads.
- `scripts/gate.sh` exits 0 with nothing else set (default threads). If it fails for another reason under load, show it.
- `docs/coordinator.md` no longer tells coordinators to set `RUST_TEST_THREADS=4`, or the report says why it must stay.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

# Brief: docket-v4f

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-deadcoordinator on fix/docket-v4f-dead-coordinator-fallback. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-v4f --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-v4f question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-v4f/report.md, not inside this worktree. Then run `hc send t1fx "[docket-v4f report] /home/rpmessner/dev/utils/docket/builds/docket-v4f/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
A repo whose only terminal labelled role=coordinator is dead or cannot receive notices is covered by the live global coordinator, with a warning that names the dead terminal, instead of being unreachable.


## Read first
- `AGENTS.md`; the ticket file `tickets/docket-v4f.md` in this worktree; the coordinator section of `docs/specs/docket.md`.
- `crates/docket-core/src/coordinator.rs` (`Route` resolution and its tests), `crates/docket-cli` `coordinator` output, and where the window shows the coordinator line.
- `rg -n 'unreachable|global_address' ~/dev/utils/skills` (read only) to see what the skills repo reads from `docket coordinator --json`.


## Tickets
docket-v4f. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the `Route` seam in docket-core and the CLI JSON seam. `diagnosing-bugs`: reproduce the reported case in a test first.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 68ab017d58866f901ab37867f985d455f2f91b4b: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- The owner decided: fall back to the global coordinator and keep a warning. With no live global coordinator the repo stays unreachable.
- The warning names the dead terminal and says to remove its label; it appears in `docket coordinator` text, in JSON under a documented key, and in `docket check` warnings.
- Existing JSON keys keep their meaning; additions only. List every JSON addition in the report for the skills coordinator.
- This worktree is based on the park-project branch (pull request 145, not merged yet) because it changes the same routing code: a parked project stays silent, parked wins over the fallback.


## Scope and boundaries
- Allowed: `crates/docket-core/src/coordinator.rs` and its tests, `crates/docket-cli` coordinator and check output, the window's coordinator line text if it shows the state, `docs/specs/docket.md`, `README.md` JSON examples. Do not edit the skills repo.
- docket-4bo.13 (far machines) builds on this later; do not start it.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under the lint limit of 100 lines.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window. Captures use made-up data, offscreen.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close: the coordinator does those.
- `crates/docket-cli/src/args/tests.rs` holds a table of every command path and `crates/docket-cli/tests/fixtures/help.txt` the default help: a new or changed command must be added to both.
- Merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate; ask me if it collides.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-v4f devserve up`; otherwise use the launch owner docket-deadcoordinator. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-v4f/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- The reported case is a failing test first, then passes; the no-global case and the parked case are tested.
- Spec and README updated; JSON additions listed.
- A `## Try it` block for the owner (a command on made-up data is fine).
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

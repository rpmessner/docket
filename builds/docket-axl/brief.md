# Brief: docket-axl

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-holdpull on fix/docket-axl-hold-on-pull. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-axl --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-axl question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. Do not build it.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-axl/report.md, not inside this worktree. Then run `hc send t1fx "[docket-axl report] /home/rpmessner/dev/utils/docket/builds/docket-axl/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
A ticket that is only waiting for the owner's Approve on a pull request shows up as exactly that: the pull request on his Pull requests tab. No entry under Your steps is created for it, and agents cannot create one by wording a hold or a step as an approval request.


## Read first
- `AGENTS.md`; `tickets/docket-axl.md` in this worktree (the owner's words, cause, what it touches and leaves alone, how to check).
- The hold command and where it creates an owner step: `rg -n 'waits.on|waits_on|s-hold' crates/docket-core/src crates/docket-cli/src | head -40`; how the Go queue reports a held ticket (`ready --go --json` pickup values) and how holds go stale or clear; `docket hold --help`.
- The wording check to reuse: where `question new` refuses pull approval requests (docket-u03: `rg -n 'merge|approve|land|ship' crates/docket-cli/src/question crates/docket-core/src/question | head`), and `crates/docket-core/src/forge.rs` for parsing a pull request URL (`pull_identity`).
- How docket knows a pull request's state without a network call in the hot path: `crates/docket-core/src/pull*`, the pull list the window reads, `docket pull show`.
- `docs/specs/docket.md` sections on holds, steps and the Go queue; `README.md` "Hold approved work".
- Skills: `tdd`, `verify-before-claiming`.


## Tickets
docket-axl. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the CLI seam with scratch repos and a temporary HOME: `hold <id> --reason R --waits-on <pull request URL>` creates no step and reports the pull request as the wait target in `hold --list --json` and `ready --go --json`; the hold clears when that pull request is merged or closed (decide from the code how docket learns that: on the next read that already knows pull state, never a new network call inside `ready`; if no such read exists, stop and ask); owner-waiting holds and `step create` refuse approval wording with an error that names the right command; a genuine owner step still works.
- The hold's wait target is a small closed set: keep it an enum with exhaustive matches; if clearing adds lifecycle states, declare them as a table (house rule: state machine skeleton).

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 00fe07caac52172bc8091f0d4cc8638d4731b88c: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- The pull request on the Pull requests tab is the whole ask. Never a question, never a step, for an approval or a merge.
- The refusal error must be enough for an agent to fix its call: say that approvals are asked by the open pull request itself, and show the hold form that waits on the pull request URL.
- Existing owner steps that were created by such holds are left alone (history).
- The dispatch skill's wording is another repo: write the exact sentence it should carry in the report for the coordinator to route.


## Scope and boundaries
- Allowed: the hold and step commands in `crates/docket-core` and `crates/docket-cli`, their tests, help text, `crates/docket-cli/src/catalog.rs` and `src/skill.txt` entries for hold and step, `crates/docket-cli/src/args/tests.rs` and `crates/docket-cli/tests/fixtures/help.txt` where covered, `README.md` "Hold approved work", `docs/specs/docket.md`.
- Other builds are nearby: docket-of9 in `pull/` and question read paths; docket-oa6 in the step record and `step create` flags (it is adding rich step fields: keep your `step create` change to the wording check only, and list the lines). Merge `origin/feat/docket-dnc.37.3-split-desk` before the final gate.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under 100 lines.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window. Tests never write holds or steps in the real repo.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-axl devserve up`; otherwise use the launch owner docket-holdpull. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-axl/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- The checks in the ticket's "How to check" pass as named tests.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

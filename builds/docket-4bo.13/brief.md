# Brief: docket-4bo.13

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-farcoordinators on feat/docket-4bo.13-far-coordinators. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-4bo.13 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-4bo.13 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-4bo.13/report.md, not inside this worktree. Then run `hc send t1fx "[docket-4bo.13 report] /home/rpmessner/dev/utils/docket/builds/docket-4bo.13/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Remote window, slice 6: far coordinators. From this window the owner chooses a project on another machine and can start its coordinator there (headless, returning a verified address), focus its terminal in this Herdr, or resume one that ended. Requirement: `docs/specs/remote.md` R13 and R13a.


## Read first
- `AGENTS.md`; `tickets/docket-4bo.13.md` and `tickets/docket-4bo.md` in this worktree; `docs/specs/remote.md` (slice 6, R13, R13a and what they cite); `builds/docket-4bo.9/report.md` (the slicing), `builds/docket-4bo.14/report.md` and `builds/docket-4bo.11/report.md` (how slices 2 and 3 were built: read closely).
- `crates/docket-core/src/coordinator.rs` (`Route`; this worktree includes docket-v4f, which adds the covered-with-warning case) and `crates/docket-core/src/remote/`; `crates/docket-window/src/machines/` (`action.rs` state table, `transport.rs`, `view.rs`); the Local coordinator line and its Start / Focus / Resume controls, which you reuse.
- `hc --skill` for how Herdr addresses terminals on another machine; `~/dev/utils/skills/skills/dispatch/` (read only) for how a coordinator is launched locally.


## Tickets
docket-4bo.13. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- The action state table checked for every state and event pair; rendered tests at 658 and 1198 with the recording fake transport and a fake Herdr; a scratch CLI test for any new far verb. `tdd`. Extend the existing state-machine table; do not add flags beside it.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 0f24a3bdce32b89b87827677279fd64ea53bf1c5: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Herdr runs, docket records: the window never starts the far Herdr and stores no session state. It asks; Herdr and the far launcher act.
- Start returns a verified address or a plain failure; nothing is assumed started. Focus shows the far terminal in this Herdr; when Focus fails there is no fallback launch.
- Launcher support on the far side lives in the skills repo, not here. Do not edit that repo. As early as you can, send me exactly what you need from it (`[docket-4bo.13 question]` with the command shape, arguments and JSON you expect back); I ask the skills coordinator. Build against a fake of that contract meanwhile.
- A parked project and a project covered by the global coordinator read the same on the far machine as locally (docket-mko, docket-v4f): parked is silent; covered names the global coordinator.
- Pull requests and Go on the far machine stay read-only (other slices). docket-4bo.12 (far approvals) is waiting on a separate design change; do not start it.


## Scope and boundaries
- Allowed: `crates/docket-core/`, `crates/docket-cli/`, `crates/docket-window/`, `crates/docket-wire/` if a snapshot shape lives there, `docs/specs/remote.md`, `README.md`. Do not contact `work_mac` or any other machine; tests use fakes only. This repo is public: the other machine is only ever `work_mac`, and nothing about it goes in any file.
- This worktree is based on the docket-v4f branch (pull request 156), itself on park-project (pull request 145); neither is merged yet. Merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate and ask me if it collides.
- Six macOS builds (docket-lqi.*) and docket-av0 (project buttons) run now in the platform and window crates; stay inside the machines area and the coordinator line.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under the lint limit of 100 lines.
- A new or changed command goes in `crates/docket-cli/src/args/tests.rs` (route table) and `crates/docket-cli/tests/fixtures/help.txt` if the default help should list it.
- This is the owner's working desktop and several builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window. Captures use made-up data.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-4bo.13 devserve up`; otherwise use the launch owner docket-farcoordinators. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-4bo.13/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- State table complete and tested; rendered tests and captures at both widths for choose, start (success and failure), focus (success and failure) and resume.
- The skills contract you built against, stated exactly.
- A `## Try it` block for the owner, saying what needs the skills side before it can be tried for real.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

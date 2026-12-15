# Brief: docket-4bo.10

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-machines on feat/docket-4bo.10-machine-switch. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-4bo.10 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-4bo.10 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-4bo.10/report.md, not inside this worktree. Then run `hc send t1fx "[docket-4bo.10 report] /home/rpmessner/dev/utils/docket/builds/docket-4bo.10/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Slice 1 of the remote window: in the real docket window the owner switches between Local and `work_mac` and reads the far side. Read only on the far machine in this slice. The owner tried the read-only prototype and said "Yes: fast enough, build the real thing this way"; in that trial he could not tell which machine a pull request row came from, and an empty Go tab looked broken.


## Read first
- `AGENTS.md` and `tickets/docket-4bo.10.md` in this worktree, and the dated notes on `tickets/docket-4bo.md` (the last note lists today's owner decisions).
- `docs/specs/remote.md` in full: R1 to R8 and R10 are this slice; R9, R11 and R12 are the next slice and shape the seams you leave.
- `builds/docket-4bo.9/report.md` (slice table) and `builds/docket-4bo.6/report.md` (the prototype, its timings and what it read).
- The prototype example `farview` and the window's top bar and picker code (`crates/docket-window/src/view/`), spec decision 44 for the top bar.


## Tickets
docket-4bo.10. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at two seams: the far snapshot command in the command line (its JSON for a scratch repo), and the link state machine (a table plus a pure `step` returning effects as data, per `principles` → state-machine-skeleton; this repo's `docket-fsm` crate).
- Rendered tests for the window at 658 and 1198. `codebase-design` for the boundary between views and where their data comes from: a view must not know whether its snapshot is local or far.
- `ui-patterns` for the empty, stale and not-connected states' wording.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against d4e1825e33e91642ae15e5ae85ddd975006d86c1: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Owner, 2026-12-14: the switch is at the far left of the top bar, always visible, and the window opens on Local (docket-q-093a04d915b62a91). Visited machines keep refreshing about every ten seconds and the switch shows a count of what waits on each (docket-q-1601096354ca1efa). The remote side will later do everything the local window can (docket-q-48dafb09591d4c08), but this slice sends no far writes. Remote Add stays off (docket-q-53a3f1ed8a2dc0b5).
- Update `docs/specs/remote.md`: mark R3, R5, R7, R11 and R14a as owner decisions with those question ids; R9, R12, R13a and R13b were taken as the draft recommends.
- Machines come from `hc machine ls --json`; far reads only through `hc exec --on <machine> --json`. Each machine keeps its own view state, pins and history. A switch never submits anything.
- Every far screen names the machine; pull request rows say they come from GitHub; an empty far Go list says why it is empty.
- The far machine needs only the command line. The owner installs the new build there himself; say in the report exactly what he must update there for the trial.


## Scope and boundaries
- Allowed: `crates/docket-core/`, `crates/docket-cli/`, `crates/docket-window/`, `crates/docket-wire/` if the snapshot shape belongs there, `docs/specs/remote.md`, `README.md`. Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Platform names stay in the platform crate. Functions stay under the lint's 100 lines.
- Tests use a fake `hc` and scratch repos at literal paths. Do not run anything on the real far machine and do not use the real user config or this clone's stores. This repo is public: the far machine is `work_mac` and nothing else; no host names, account names or home paths.
- This is the owner's working desktop. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals.
- Scratch windows follow AGENTS.md (workspace 15, silent, closed and checked before reporting). Never drive, capture or close the owner's own window. Captures use made-up data only.
- Known and not yours: on the integration branch `repository_tickets_round_trip` (docket-core, `tests/go.rs`) currently fails on `tickets/docket-dnc.37.md`, which carries an old-style Go line. Do not touch that file or the test; the coordinator is getting it fixed and you will merge the fix before your final gate.
- No other build is running in this repo. The ticket file in this worktree is already the right version; do not copy ticket files from anywhere else.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-4bo.10 devserve up`; otherwise use the launch owner docket-machines. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-4bo.10/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- The snapshot command exists, is tested against a scratch repo, and its JSON and version are in `docs/specs/remote.md` as built.
- The link state table and its `step` are tested for every state and event in R7 and R8.
- Rendered tests at 658 and 1198: the switch with a count, a far Questions screen, a far pull request list, an empty far Go list, stale with age, not connected with Retry, far docket missing or too old.
- A test proves no far write command can be issued from this slice.
- Before and after captures (made-up data) of the top bar at both widths and of each far state.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0 after merging the integration branch (or the only failure is the known one above, stated plainly).
- A `## Try it` block for the owner: what to update on the far machine, what to click here, and what he should see, including pulling the link and pressing Retry.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

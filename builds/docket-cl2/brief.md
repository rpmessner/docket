# Brief: docket-cl2

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-doneturn on fix/docket-cl2-done-turn-not-building. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-cl2 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-cl2 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-cl2/report.md, not inside this worktree. Then run `hc send t1fx "[docket-cl2 report] /home/rpmessner/dev/utils/docket/builds/docket-cl2/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
A build whose terminal is still open but whose turn has ended is not "building". Today `docket stalled` counts any live terminal carrying the ticket label as building, so a build that finished and whose report never reached its coordinator sat for 90 minutes with nothing flagging it, and the Stop hook that relies on `stalled` did not fire. The owner's standing aim, 2026-12-14: agents stop only when there is no work left or he parked them.


## Read first
- `AGENTS.md`; `tickets/docket-cl2.md` and `tickets/docket-akf.md` in this worktree.
- `crates/docket-core/src/stalled.rs`, the Herdr snapshot reader in `crates/docket-core/src/herdr.rs`, pickup in `ready --go --json`, `docket capacity`.
- `docs/specs/docket.md` on stalled, accounted kinds, pickup and capacity; how the window's Go tab shows Building.


## Tickets
docket-cl2. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the core seam: a fake Herdr snapshot in, accounted kind and pickup out, as a table of cases (working, idle, done, blocked, error, no status, finished terminal, several terminals for one ticket, a scratch terminal with the ticket label).
- `principles` → state-machine-skeleton: the kinds are a closed table.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 9d4d3e0e4c5545cfc102b95350955d682f2bbca2: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Herdr's native status is the evidence: `working` is building. `done` or `idle` with the terminal still live is a new kind meaning the build ended its turn and the coordinator has not closed it out; name it in plain words in the window (for example "Finished its turn, not closed out") and give it its own `kind` in `stalled --json` and its own `pickup` in `ready --go --json`. `blocked` and `error` are their own kinds too. A terminal with no native status keeps today's behaviour.
- The new kinds are not accounted: `stalled` reports them, so the Stop hook fires.
- `docket capacity` does not count a done-turn build as running. Scratch terminals (label `scratch=1`) never count, even when they also carry a ticket label; this was noted on docket-0dt as double counting: fix it here and say so in the report.
- The window shows the new kind distinctly from Building on the Go tab and Board.
- Docket reads Herdr and must work without it: with Herdr unavailable the result is unknown, never "nothing building".


## Scope and boundaries
- Allowed: `crates/docket-core/`, `crates/docket-cli/`, `crates/docket-window/` (the wording and placement of the new kinds only), `docs/specs/docket.md`, `README.md`. Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Functions stay under the lint's 100 lines.
- Tests use fake snapshots and scratch repos; never the real Herdr, the real user config or this clone's stores. Do not start, label or end real terminals to test this.
- This is the owner's working desktop and five builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Scratch windows per AGENTS.md. Never drive, capture or close the owner's own window. Captures use made-up data.
- Sibling builds now running in the same crates: docket-fow (hold kinds in `stalled.rs` and a state for work waiting on the owner's trial: you own the build-terminal kinds, it owns the hold kinds), docket-s2p (new tickets lead the Go tab), docket-b1a (finished epics), docket-4bo.14 (remote answers). Keep your change small in the window; merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate. Ask me if a sibling's merged change collides.
- The JSON kinds are read by the skills repo's dispatch scripts and Stop hook. List every new or changed `kind` and `pickup` value in the report so the coordinator can tell the skills coordinator. Do not edit the skills repo.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-cl2 devserve up`; otherwise use the launch owner docket-doneturn. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-cl2/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- The table of snapshot cases is tested for `stalled --json`, `ready --go --json` pickup and `capacity --json`.
- The window shows the new kind; rendered test at 658 and 1198 with before and after captures (made-up data).
- Spec updated with the kinds; README if a reader needs it.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.
- The report lists the JSON changes for the skills repo and a `## Try it` block.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

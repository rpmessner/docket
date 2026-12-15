# Brief: docket-fow

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-trialwait on feat/docket-fow-waiting-on-trial. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-fow --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-fow question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-fow/report.md, not inside this worktree. Then run `hc send t1fx "[docket-fow report] /home/rpmessner/dev/utils/docket/builds/docket-fow/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Work that is built, merged and installed but stays open for the owner to try it must read as "waiting on you, here is what to try", never as approved work nobody is building. Owner, 2026-12-14: "are you stalled? ... i see two tickets marked go right now for docket and nothing building". Two finished tickets sat under coordinator holds with a prose reason; the window showed idle Go, `docket stalled` called them held, and the coordinator ended its turn.


## Read first
- `AGENTS.md`; `tickets/docket-fow.md` and `tickets/docket-akf.md` in this worktree.
- `docs/specs/docket.md`: holds, owner steps (33), stalled and accounted kinds, pickup in `ready --go --json`, the Go tab's Approved section.
- `crates/docket-core/src/stalled.rs`, the hold store and `docket hold`, `crates/docket-window/src/go.rs`, the Your steps view.
- `docs/coordinator.md` close-out steps.


## Tickets
docket-fow. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the core seam: the accounted kinds table (a ticket and its holds, steps, questions, builds in; one kind out). Then `stalled --json`, `ready --go --json` pickup, then rendered tests at 658 and 1198.
- `principles` → state-machine-skeleton for the ticket's "who has the next move" state. `ui-patterns` for the wording.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 9d4d3e0e4c5545cfc102b95350955d682f2bbca2: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- A hold with `--waits-on owner` already creates an owner step; that step is the thing the owner acts on. Build on it rather than adding a second record: a hold that waits on the owner for a trial carries what to try and what he should see, and the window shows the ticket under what waits on him, with those words and the step's Done / Cannot do controls, on the Go tab's approved section and in the ticket views. It never appears as Ready or idle approved work.
- `docket stalled` (which the coordinators' Stop hook relies on) reports as not accounted a hold that waits on nothing (no owner, no ticket) once it is older than a threshold; the kind names the hold reason. Choose the threshold from how the dispatch script `go-state.py` treats `stale_holds` today and state it; make it a constant in one place.
- `docs/coordinator.md` close-out: when a ticket stays open for the owner to try, the coordinator ends with `docket hold --waits-on owner` whose text is the try-it instruction in plain words (what to do, what he should see), never a bare hold and never a status note. Write that step into the routine.
- The step boilerplate "Then: Resume <ticket>" confused the owner when shown as if it were his instruction. Make the card show the instruction as the instruction and the "then" line clearly as what the agent will do next.
- Agents get no new power.


## Scope and boundaries
- Allowed: `crates/docket-core/`, `crates/docket-cli/`, `crates/docket-window/`, `docs/specs/docket.md`, `docs/coordinator.md`, `README.md`. Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Functions stay under the lint's 100 lines.
- Tests use scratch repos at literal paths and a fake Herdr snapshot; never the real user config, this clone's stores, or other repos.
- This is the owner's working desktop and five builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Scratch windows per AGENTS.md (workspace 15, silent, closed and checked). Never drive, capture or close the owner's own window. Captures use made-up data.
- Sibling builds now running in the same crates: docket-s2p (new tickets needing a decision lead the Go tab), docket-cl2 (`stalled` and pickup for a build whose turn ended: you both edit `stalled.rs`; cl2 owns the build-terminal kinds, you own the hold kinds), docket-b1a (finished epics in check, Board, Graph and Go tab), docket-4bo.14 (remote answers). Keep your change to your own section and helper module; merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate. Ask me if a sibling's merged change collides.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-fow devserve up`; otherwise use the launch owner docket-trialwait. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-fow/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- A scratch ticket held for an owner trial is listed under what waits on the owner in `ready --go --json` and in the window, with the try-it text; never as idle approved work. Rendered at both widths.
- `stalled --json` flags an aged hold with no wait target and leaves a fresh one alone; tested with a fake clock.
- The step card change is rendered and tested.
- `docs/coordinator.md` and the spec updated; README if a reader needs it.
- Before and after captures (made-up data).
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.
- A `## Try it` block for the owner.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

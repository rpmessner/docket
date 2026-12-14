# Brief: docket-0dt

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-buildlimit on fix/docket-0dt-build-limit. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-0dt --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-0dt question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-0dt/report.md, not inside this worktree. Then run `hc send t1fx "[docket-0dt report] /home/rpmessner/dev/utils/docket/builds/docket-0dt/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
The number of builds that may run is the owner's decision, and docket says so loudly while he has not made it. Owner, 2026-12-14: "why if none of these docket tickets are blocking any others are we only working one? ... it is a gap in our process I would like to remediate." His decision (docket-q-cccb6f786563f52c): he sets a number in the window (Builds button); coordinators fill exactly that many slots; docket warns while none is set.


## Read first
- `AGENTS.md`; `tickets/docket-0dt.md` in this worktree, including its Notes.
- `crates/docket-core`: capacity and the build limit (user config), `check`. `crates/docket-cli`: `capacity`, `ready --go`. `crates/docket-window`: the Builds button and bottom bar ("Builds N · no limit configured").
- `docs/specs/docket.md` on capacity and limits; README where the capacity JSON is documented for the skills repo.


## Tickets
docket-0dt. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the CLI seam in scratch repos with fake Herdr snapshots: `capacity --json` and `check` with no limit, with a limit, at the limit.
- Rendered tests at 658 and 1198 for the unset state. `ui-patterns` for the wording.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against ef4412100a67f01591d664a8adebcd3f123a2ff4: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Unset is not unlimited. With no global limit, `capacity --json` reports a distinct status (keep the existing `limit: null`; make `status` and `remaining` say that no number has been chosen, and `next` empty) so a reader cannot take it for free capacity. Document the exact JSON in the README; list every changed key and value in the report for the skills coordinator.
- `docket check` in the main checkout warns while no limit is set.
- The window stops showing "no limit configured" as a neutral fact: the Builds control reads as something waiting on the owner (warning colour, plain words such as "Set how many builds may run"), and opens the existing limit editor. If approved work is waiting only for that, say so on the Go tab.
- Build slots are counted by distinct ticket; `scratch=1` terminals never count. docket-cl2 (round 3 in progress, not yet merged) already does the scratch exclusion in `herdr.rs`; do not redo it, and say in the report if your tests depend on it.
- No default derived from the machine: the owner chose "set a number".
- Out of scope here: the dispatch brief template and coordinator rules (skills repo) and `scripts/gate.sh` (protected). If you think the gate needs resource rules, write the proposed change in the report; do not edit it.


## Scope and boundaries
- Allowed: `crates/docket-core/`, `crates/docket-cli/`, `crates/docket-window/`, `docs/specs/docket.md`, `README.md`. Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Functions stay under the lint's 100 lines.
- Tests use fake snapshots and scratch repos with a temporary config home; never the real Herdr, the real user config or this clone's stores. Never set or change the owner's real limit.
- This is the owner's working desktop and several builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Scratch windows per AGENTS.md. Never drive, capture or close the owner's own window. Captures use made-up data.
- Sibling builds in the same crates: docket-cl2 (build-terminal kinds, capacity exclusions), docket-b1a (finished epics, Go tab). Just merged: docket-s2p (Go tab leads with new decisions), docket-fow (owner waits). Keep window changes small; merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate. Ask me if a sibling's change collides.
- Do not edit the skills repo. Do not create, copy or edit ticket files other than through `docket` on your own ticket.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-0dt devserve up`; otherwise use the launch owner docket-buildlimit. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-0dt/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- `capacity --json` with no limit cannot be read as free capacity; tested; JSON documented.
- `check` warns with no limit and not with one.
- Rendered tests and before and after captures (made-up data) of the unset state at both widths.
- Spec and README updated.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.
- A `## Try it` block for the owner, and the list of JSON changes for the skills coordinator.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

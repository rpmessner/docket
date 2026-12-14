# Brief: docket-8oi

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-buildlimit on fix/docket-8oi-waiting-for-slot. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-8oi --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-8oi question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-8oi/report.md, not inside this worktree. Then run `hc send t1fx "[docket-8oi report] /home/rpmessner/dev/utils/docket/builds/docket-8oi/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Approved work that cannot start because the build limit is unset or reached gets its own accounted state. docket-0dt (already on this branch, pull request 140, not installed) made an unset limit grant no slots, but such a ticket still reads `unclaimed` and is not accounted, so the coordinators' Stop hook would tell them for ever to act on work they may not start. The skills coordinator found this in review; pull request 140 cannot be installed without it.


## Read first
- `AGENTS.md`; `tickets/docket-8oi.md` in this worktree; `builds/docket-0dt/report.md` and `brief.md` (the previous round on this branch).
- `crates/docket-core/src/capacity.rs`, `pickup.rs`, `stalled.rs`; `crates/docket-cli` `ready`, `stalled`, `capacity` output; `crates/docket-window` Go tab pickup rows and Board lanes.
- `docs/specs/docket.md` decision 39 and the capacity section; README JSON examples.


## Tickets
docket-8oi. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd`: one table across `ready --go --json`, `stalled --json` and `capacity --json` with fake Herdr snapshots in scratch repos, like `build_turns_agree_across_commands`.
- Rendered tests at 658 and 1198. `ui-patterns` for wording.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against f9ceb0caf65375a5b4fa5c47d771feb2ea2742ed: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- The name is fixed and already given to the skills coordinator: `waiting_for_slot`, the same string in `ready --go --json` pickup and `stalled --json` accounted.kind, with `why`: `limit_unset` or `limit_reached`. Accounted. If you find a reason a name must differ, stop and ask me before changing it.
- It applies only to a ticket that would otherwise be `unclaimed` and is not in capacity `next`. Everything earlier in the order wins: a working build, questions, steps, holds, pull requests, stopped terminals. A per-repo limit reached is `limit_reached`. Herdr unavailable stays as today: unknown is not waiting.
- When several tickets compete for fewer slots than there are tickets, the ones in `next` stay `unclaimed` (the coordinator must launch them) and the rest are `waiting_for_slot`. `stalled` must still report the unclaimed ones.
- `capacity.excluded` gains a matching key only if that is consistent with how the other pickups are counted there; say which you chose.
- Window: Go tab and Board show these as waiting for a slot, or "waiting for you to set the build limit" pointing at the Builds control; never as Ready work nobody picked up.
- docket-cl2 (pull request 134, not merged) adds `turn_ended`, `build_blocked`, `build_error` in the same files and one precedence table in decision 39. It is not on this branch. Keep your change shaped so the merge is a matter of adding one row; do not copy its code.


## Scope and boundaries
- Allowed: `crates/docket-core/`, `crates/docket-cli/`, `crates/docket-window/`, `docs/specs/docket.md`, `README.md`. Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Functions stay under the lint's 100 lines.
- This branch is stacked on `fix/docket-0dt-build-limit`. Merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate.
- Tests use fake snapshots and scratch repos with a temporary config home; never the real Herdr, the real user config or this clone's stores. Never set or change the owner's real limit.
- This is the owner's working desktop. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Scratch windows per AGENTS.md. Never drive, capture or close the owner's own window. Captures use made-up data.
- Do not edit the skills repo. Do not create, copy or edit ticket files other than through `docket` on your own ticket.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-8oi devserve up`; otherwise use the launch owner docket-buildlimit. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-8oi/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- The table passes: unset; reached globally; reached per repo; room available; more tickets than slots; Herdr unavailable.
- `stalled` exits clean when the only approved work is waiting for a slot.
- Rendered tests and before and after captures (made-up data) at both widths.
- Spec table, README JSON updated; every new or changed JSON value listed in the report for the skills coordinator.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.
- A `## Try it` block for the owner.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

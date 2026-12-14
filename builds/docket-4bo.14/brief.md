# Brief: docket-4bo.14

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-faranswers on feat/docket-4bo.14-far-answers. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-4bo.14 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-4bo.14 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-4bo.14/report.md, not inside this worktree. Then run `hc send t1fx "[docket-4bo.14 report] /home/rpmessner/dev/utils/docket/builds/docket-4bo.14/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Slice 2 of the remote window: the owner answers a question that lives on `work_mac` from the window here. A typed answer is a draft kept on this machine; a sent answer applies exactly once on the far machine even when the link drops or a reply is lost. This is the first slice that writes to the far machine, and it sets the action protocol every later slice reuses.


## Read first
- `AGENTS.md` and `tickets/docket-4bo.14.md` in this worktree, and the dated notes on `tickets/docket-4bo.md`.
- `docs/specs/remote.md`: R9 (action states), R11 (the act command and its vocabulary), R12 (results and receipts), and R8 for drafts when the link is down. R11's table lists every operation; this slice builds `answer`, `set_aside`, `need_evidence`, `reopen` and `resend_notice` only.
- Slice 1, which this branch is stacked on: `crates/docket-cli/src/remote.rs`, `crates/docket-core/src/remote.rs`, `crates/docket-core/src/herdr.rs` (the far adapter that today can construct only the snapshot command), `crates/docket-window/src/machines/` (link table, transport, view), and `builds/docket-4bo.10/report.md`.
- How a local answer is validated and recorded today (question kinds, transitions, notices): spec decisions 16 to 21 and the code behind `docket question`.


## Tickets
docket-4bo.14. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at three seams: the far `docket remote act` command against a scratch repo (apply once, refuse a repeat of the same id, refuse a stale version, refuse anything outside this slice's operations); the receipt store (crash between write and reply, lookup by id, retire an absent id before a changed request); the action state machine in the window (a table plus a pure `step` returning effects as data, `principles` → state-machine-skeleton, this repo's `docket-fsm`).
- Rendered tests at 658 and 1198 for each action state on a far question card.
- `codebase-design`: the far adapter grows from one fixed verb to a closed list; keep it a closed list that a test enumerates. `ui-patterns` for the wording of sent, not confirmed, refused and changed.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 433c5f7648ada2bbb62aa784a9071d7b8558e08c: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Owner, 2026-12-14 (docket-q-48dafb09591d4c08): the remote side may do everything the local window can. This slice does questions only.
- docket-4bo.4 (owner): a typed answer stays as a draft in the window on this machine and survives a dropped link and a restart. An action sent but not confirmed shows "Sent, not confirmed" and is never resent by itself; on return the window reads the far record, shows confirmed if the action is there, otherwise offers Send again. A question that changed underneath is shown again before submit. Every action carries its own id so the far docket refuses a repeat.
- R9 and R12 taken as the draft recommends: ids persist across restarts; an explicit retry reuses the same id; an absent id is retired before a changed request replaces it; if publication cannot be proved either way it stays unconfirmed.
- The far docket runs with the owner assertion exactly as the local window does; no new permission for agents. `remote act` must refuse when not invoked as the owner's window would.
- The far card uses the same answer controls as a local question card. The line "Read only for now" goes away for questions and stays for pull requests and Go.


## Scope and boundaries
- Allowed: `crates/docket-core/`, `crates/docket-cli/`, `crates/docket-window/`, `crates/docket-wire/`, `docs/specs/remote.md`, `README.md`. Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Functions stay under the lint's 100 lines.
- Tests use a fake `hc` and scratch repos at literal paths. Run nothing on the real far machine; never use the real user config or this clone's stores. This repo is public: the far machine is `work_mac` only; no host names, account names or home paths.
- This is the owner's working desktop. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. No scratch windows unless needed, and then per AGENTS.md (workspace 15, silent, closed and checked). Never drive, capture or close the owner's own window. Captures use made-up data.
- This branch is stacked on `feat/docket-4bo.10-machine-switch` (pull request 129, not yet merged). Before your final gate, merge `origin/feat/docket-dnc.37.3-split-desk`; if 129 has merged it will apply cleanly. If the coordinator tells you slice 1 changed, merge its branch.
- Do not create, copy or edit ticket files. The ticket files in this worktree are the right versions. No other build is running in this repo.
- Wording for the owner: no development words on screen (slice, snapshot, receipt, act).


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-4bo.14 devserve up`; otherwise use the launch owner docket-faranswers. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-4bo.14/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- `docket remote act` exists for this slice's operations, tested for apply-once, repeat refusal, stale version refusal and crash recovery; its JSON is in `docs/specs/remote.md` as built.
- The far adapter's closed list of commands is enumerated by a test; nothing else can be issued.
- The action state table and its `step` are tested for every state and event in R9.
- Rendered tests and captures at both widths: draft kept while not connected, sent, sent not confirmed with Send again after a checked absence, confirmed, refused, changed underneath shown again.
- A test restarts the window state mid-draft and mid-send and shows nothing is lost and nothing is sent twice.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.
- A `## Try it` block for the owner using a disposable question on the far machine: what to update there, what to click, what he should see, including pulling the link mid-send.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

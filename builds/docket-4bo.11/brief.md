# Brief: docket-4bo.11

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-farsteps on feat/docket-4bo.11-far-steps. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-4bo.11 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-4bo.11 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-4bo.11/report.md, not inside this worktree. Then run `hc send t1fx "[docket-4bo.11 report] /home/rpmessner/dev/utils/docket/builds/docket-4bo.11/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Remote window, slice 3: the owner's steps on another machine. From this window he completes a far step with a result, declines another with a reason, and sees the history; the matching owner hold on the far side ends. Slices 1 and 2 are merged (read-only tabs; answering far questions).


## Read first
- `AGENTS.md`; `tickets/docket-4bo.11.md` and `tickets/docket-4bo.md` in this worktree; `docs/specs/remote.md` (slice 3 and the R-numbers it cites); `builds/docket-4bo.9/report.md` (the slicing) and `builds/docket-4bo.14/report.md` (how slice 2 was built: read this closely).
- `crates/docket-core/src/remote/` (`actions.rs`: reservation by request id, lookup, retire), `crates/docket-cli/src/remote.rs`, `crates/docket-window/src/machines/` (`action.rs` state table, `decisions.rs`, `transport.rs`, `view.rs`), and the Local Your steps tab whose controls you reuse.


## Tickets
docket-4bo.11. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Same seams as slice 2: the scratch CLI test for `remote act` operations, the action state table checked for every state and event pair, rendered tests at 658 and 1198 with the recording fake transport. `tdd`; the state-machine skeleton already exists, extend its table.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against b7c4fcc7fb5684e7d854cc3fe94c9cbf4dc190e4: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Reuse slice 2's machinery unchanged in kind: one durable reservation per request id, retries compete for it, a committed action is identified by history id and resulting version, Send again only after the far side confirms absence and the step is unchanged, drafts (the result text, the reason) kept on this machine across restart and lost connection.
- New act operations: `step_done` (optional result text) and `step_cannot_do` (reason required). The far side is still asked with exactly three verbs: snapshot, act, retire.
- The snapshot gains what the tab needs: the far machine's open owner steps and their recent history, with a version per step. Older far dockets that lack it show "Update docket on <machine> to see steps", not an empty tab.
- The far Your steps tab uses the same cards and buttons as Local (Done, Add result, Cannot do, copy). Plain status sentences, as slice 2.
- Completing a step that belongs to an owner hold ends that hold on the far side exactly as it does locally.
- The Confirmed line in slice 2 shows a raw timestamp (`2026-12-14T15:00:03Z`). Fix it here for questions and steps alike: show times as the rest of the window does.
- Pull requests and Go on the far machine stay read-only (slices 4 and 7). Siblings docket-4bo.12 and docket-4bo.13 wait for this to merge.


## Scope and boundaries
- Allowed: `crates/docket-core/`, `crates/docket-cli/`, `crates/docket-window/`, `crates/docket-wire/` if the snapshot shape lives there, `docs/specs/remote.md`, `README.md`. Do not contact `work_mac` or any other machine; tests use the recording fake only. This repo is public: the other machine is only ever `work_mac`, and nothing about it goes in any file.
- Sibling builds in the window crate: docket-mko (top bar, picker), docket-s1m (Your steps and holds: it changes when a hold creates a step; keep your far steps list reading whatever steps exist), docket-8oi (Go tab pickup).
- Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Functions stay under the lint's 100 lines.
- This is the owner's working desktop and several builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Scratch windows per AGENTS.md. Never drive, capture or close the owner's own window. Captures use made-up data.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. Merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate; ask me if a sibling's merged change collides.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-4bo.11 devserve up`; otherwise use the launch owner docket-farsteps. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-4bo.11/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- `remote act` tested for `step_done` and `step_cannot_do`: duplicate request, changed payload, stale version, lookup, retire, crash between reservation and write.
- Action table checked for all pairs; rendered tests and captures (made-up data) at both widths: draft kept offline, sent, unconfirmed, confirmed, refused, changed.
- The timestamp fix shown in a capture.
- `docs/specs/remote.md` wire examples updated.
- A `## Try it` block for the owner's trial on work_mac.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

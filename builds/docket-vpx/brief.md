# Brief: docket-vpx

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-worktreerevoke on fix/docket-vpx-refuse-revoke-in-worktree. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-vpx --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-vpx question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-vpx/report.md, not inside this worktree. Then run `hc send t1fx "[docket-vpx report] /home/rpmessner/dev/utils/docket/builds/docket-vpx/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
An owner Remove go or Park typed in a build worktree no longer leaves the main checkout wrong. Left open by docket-dnc.45: such a revocation revokes the shared mark but edits only that worktree's ticket file, so the main checkout copy stays open without Go; `check` in main warns and `park-unmarked` repairs it.


## Read first
- `AGENTS.md`; `tickets/docket-vpx.md` in this worktree; `builds/docket-dnc.45/report.md`.
- `crates/docket-core/src/repository/write/` (decision, triage, keep), how the main checkout is found from a linked worktree, `crates/docket-cli` `go --clear`, `park-unmarked` and any other owner command that changes status.
- `docs/specs/docket.md` on Go, Backlog and linked worktrees.


## Tickets
docket-vpx. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the CLI seam with a real scratch repo and a real `git worktree add` at literal scratch paths.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against b7c4fcc7fb5684e7d854cc3fe94c9cbf4dc190e4: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Owner answer, 2026-12-14 (docket-q-b474e407584ec365): refuse there and say to run it in the main checkout. So: an owner command that revokes approval or parks, run from a linked worktree, exits 2 before writing anything, with a message that names the main checkout path and the exact command to run there.
- Find every owner command with the same hazard (changes approval or status for tickets whose owner record is shared) and apply the same rule; list them in the report. Approving (`go <id> --owner`) from a worktree: report what happens today and apply the same refusal if it has the same hazard.
- The window is not affected (it always acts on the main checkout); confirm with a test or by reading and say which.
- The guard command expectations under `guard/` are protected. If a refusal message or exit code is pinned there and must change, stop and send me the exact line; the owner has to approve that edit.


## Scope and boundaries
- Allowed: `crates/docket-core/`, `crates/docket-cli/`, `docs/specs/docket.md`, `README.md` if it documents these commands. Tests never use this clone's stores or the real config.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Functions stay under the lint's 100 lines.
- This is the owner's working desktop and several builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Scratch windows per AGENTS.md. Never drive, capture or close the owner's own window. Captures use made-up data.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. Merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate; ask me if a sibling's merged change collides.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-vpx devserve up`; otherwise use the launch owner docket-worktreerevoke. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-vpx/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- From a real linked worktree, no owner command leaves main with an open ticket outside Go and Backlog; each refused command tested, with nothing written.
- The same commands still work in the main checkout.
- Spec updated.
- A short `## Try it` for the owner (two commands in a scratch repo), or say why none is useful.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

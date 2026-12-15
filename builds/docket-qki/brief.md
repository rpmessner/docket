# Brief: docket-qki

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-ghdrain on fix/docket-qki-drain-before-timeout. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-qki --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-qki question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-qki/report.md, not inside this worktree. Then run `hc send t1fx "[docket-qki report] /home/rpmessner/dev/utils/docket/builds/docket-qki/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
A finished `gh` failure is reported as what it was, not as a timeout, when the machine is busy. Found by the docket-gsm build: `crates/docket-platform/src/checkout.rs` (around lines 75-77) checks elapsed time before taking results already queued on the pipe, so if the reader is held up past the 12 s deadline a completed sign-in failure shows as "GitHub timed out".


## Read first
- `AGENTS.md`; `tickets/docket-qki.md` in this worktree; `builds/docket-gsm/report.md` (the finding).
- `crates/docket-platform/src/checkout.rs` and its callers in `crates/docket-window/src/pulls/`; `crates/docket-cli/tests/graph.rs:200-213`.


## Tickets
docket-qki. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `diagnosing-bugs`: reproduce with an injected clock or a held reader, without loading the machine. Then `tdd` at the runner seam.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against b7c4fcc7fb5684e7d854cc3fe94c9cbf4dc190e4: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Drain results already queued before declaring a timeout; the hard deadline stays for pipes that are truly pending. A child that has not exited at the deadline is still killed as today.
- The clock or deadline is injected for tests; no sleeps, no wall-clock assertions.
- Also remove the two-second wall-clock bound in `crates/docket-cli/tests/graph.rs` if it can be made deterministic the same way; if not, say why.
- No change to messages or to the 12 s budget.


## Scope and boundaries
- Allowed: `crates/docket-platform/src/` (not its boundary test), `crates/docket-window/src/pulls/` tests if needed, `crates/docket-cli/tests/graph.rs`. No new platform names outside the platform crate. Never call the real `gh` or the network.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Functions stay under the lint's 100 lines.
- This is the owner's working desktop and several builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Scratch windows per AGENTS.md. Never drive, capture or close the owner's own window. Captures use made-up data.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. Merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate; ask me if a sibling's merged change collides.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-qki devserve up`; otherwise use the launch owner docket-ghdrain. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-qki/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- Reproduced before the fix, output in the report.
- Tests: result queued and deadline passed gives the real result; a truly pending pipe times out at the deadline.
- No `## Try it` for the owner is needed; say so.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

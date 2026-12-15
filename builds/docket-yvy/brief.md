# Brief: docket-yvy

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-refuseincomplete on feat/docket-yvy-refuse-incomplete. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-yvy --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-yvy question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. Do not build it.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-yvy/report.md, not inside this worktree. Then run `hc send t1fx "[docket-yvy report] /home/rpmessner/dev/utils/docket/builds/docket-yvy/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Work approval slice 2: an agent can no longer file an incomplete ticket or get Go onto one. `docket new` (and `update` / `reopen` where they would leave a ticket incomplete) refuses, names every missing part and shows how to retry, writing nothing; no route can grant Go to an incomplete ticket. The owner asked for exactly this: "reject the tool call and force the agent to recall with the proper fields in place".


## Read first
- `AGENTS.md`; `tickets/docket-yvy.md` in this worktree (written in the six parts); `docs/specs/work-approval.md` in full: "Refuse the write first", the refusal table and the exact stderr text, the derived rule "Go cannot be granted to an incomplete ticket by any route; tickets that already have Go, or inherit it, are unchanged", the owner's decisions by question id.
- Slice 1, merged: `crates/docket-core/src/work_approval.rs` (`check(&ticket) -> Verdict { answers, gaps }`, `Gap` displays the spec's diagnostics). Use it; do not re-implement any detection.
- Every writer to find and cover: `docket new`, `update` (body, type, labels), `reopen`, every Go grant (`go`, batch grants, the window's Approve and "Approve all ready" actions which call core, Backlog and triage `bring-back` / `mark-go`, the owner CLI forms), children created under an approved epic (they inherit Go and never pass a card: `new` is their only gate). `rg -n 'fn (new|create|grant|go|approve|bring_back|reopen)' crates/docket-core/src crates/docket-cli/src | head -60`.
- `docket check`: where warnings are produced.
- Callers that file tickets today and will start failing: `crates/docket-cli/src/skill.txt`, `catalog.rs`, README examples, test fixtures, and the dispatch and tickets skills in another repo (read-only: write the exact changes they need in your report for the coordinator to route).
- Skills: `tdd`, `verify-before-claiming`.


## Tickets
docket-yvy. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the CLI seam with scratch repos and a temporary HOME: each refusal compares stderr with the spec text exactly, exits non-zero and leaves the repo byte-identical (no partial ticket file, no id consumed if the spec says so); a retry built only from the error text succeeds.
- Go grants: table-test every route against a complete ticket, an incomplete one, a ticket that already has Go, an inherited-Go child, a bulk grant mixing complete and incomplete (decide from the spec whether the whole batch refuses or only the incomplete ones, and test it), and a racing edit that makes a ticket incomplete between check and grant (the check happens under the write lock).
- `docket check` warns for existing incomplete tickets without failing the repo.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 115609c06b823a5444f831766214d460c9533024: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- All six parts for every ticket type, chores included; no draft bypass, no owner-only shortcut (`docket new` cannot tell owner from agent).
- Existing incomplete tickets stay visible and unapprovable; existing and inherited Go marks are unchanged; no migration.
- The error text must be enough for an agent to fix the call alone. Provide a convenient way to supply the parts (the spec says how: sections in `--body`, or dedicated flags if it specifies them); `docket new --help` shows a complete example.
- Releasing order matters: this slice and the card (slice 3, docket-q90) are meant to reach the owner together so he sees why a grant failed. Build this slice complete; the coordinator decides when it merges. Say in the report what the owner sees on today's card when a grant is refused by this slice alone.
- This repo's own fixtures and examples that create title-only tickets must be updated in this slice so the gate passes.


## Scope and boundaries
- Allowed: ticket write paths and Go grants in `crates/docket-core` and `crates/docket-cli`, the minimal call-site change in `crates/docket-window` needed for a refused grant to surface an error (no new card design: that is slice 3), `docket check`, help, catalog, skill text, README, fixtures, `docs/specs/work-approval.md` for corrections.
- Other builds are active: docket-jei (window look), docket-yye (menus), docket-4bo.12 (remote), docket-lqi.22 (tests), and open pull requests 175 (steps) and 176 (holds) touch `docket-cli`: keep edits local and list overlaps. Merge `origin/feat/docket-dnc.37.3-split-desk` before the final gate.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under 100 lines.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Tests never write tickets or Go marks in the real repo.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-yvy devserve up`; otherwise use the launch owner docket-refuseincomplete. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-yvy/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- The ticket's "How to check" cases are named tests and pass.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.
- The report lists every external caller that must change, with the exact new form.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

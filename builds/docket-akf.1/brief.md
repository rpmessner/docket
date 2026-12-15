# Brief: docket-akf.1

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-wordingpass on fix/docket-akf.1-wording-pass. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-akf.1 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-akf.1 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-akf.1/report.md, not inside this worktree. Then run `hc send t1fx "[docket-akf.1 report] /home/rpmessner/dev/utils/docket/builds/docket-akf.1/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
The wording and layout leftovers from the four basic questions are fixed, and the owner is offered one vocabulary for approval actions. The ticket lists each item; this closes the epic docket-akf, so the README is updated for a reader.


## Read first
- `AGENTS.md`; `tickets/docket-akf.1.md` and `tickets/docket-akf.md` in this worktree (the list and the notes at the end are the scope); `docs/specs/docket.md` for the Go tab, Board lanes, steps and epic tiles.
- The Go tab, Board cards, Your steps cards and epic tiles under `crates/docket-window/src/`; `README.md` on the four basic questions.


## Tickets
docket-akf.1. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the rendered seam (658 and 1198). `ui-patterns` and `ux-laws` for wording, grouping and button placement. `writing-for-people` for the README.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 759f7bd9ba53936ad5b0bb70c37764db6f8eedd2: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Every item except the vocabulary needs no owner decision: fix it, or answer it with a reason if a merged change already fixed it. Several pull requests have merged since the list was written (plain labels, one filter control, CLI help, holds pointing at an existing ask): re-check each item against a fresh offscreen capture first.
- The vocabulary is the owner's call. Do not rename anything on your own. As early as you can, send me the table as `[docket-akf.1 question]`: every current label for approval actions and states (tab name Go; Approve, Mark go, Mark all go, Backlog, Keep in Backlog, Remove go, Bring back; "Ready" on the Board versus in Go; "project" for a repo versus "No project" for missing epic), where each appears, and one proposed set with a one-line reason. I file it as a question and relay his answer; build the other items meanwhile.
- A card whose build turn has ended is not Ready: say where it belongs and why in the report before moving it, since lanes are status meanings (Blocked, Ready, Building, Done).
- "Agent's next step" shows only when it adds something beyond resuming the ticket.
- This worktree is based on the one-number branch (docket-av0, pull request 158), itself on park-project (145); neither is merged. docket-av0 removed colour from non-status uses: do not reintroduce colour for emphasis. Pull request 154 (docket-2cn, open) makes titles primary text with hover underline and inert labels secondary: it already fixes "Finished · N closed" in the link colour; do not redo it, expect a small merge.


## Scope and boundaries
- Allowed: `crates/docket-window/src/` for the listed places, `docs/specs/docket.md`, `README.md`. CLI text only if the vocabulary answer changes a word the CLI also prints, and then list every changed string for the skills coordinator.
- Not yours: docket-phy (Board chrome, coordinator line), the macOS builds (docket-lqi.*), docket-4bo.13 (machines).
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under the lint limit of 100 lines.
- This is the owner's working desktop and several builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window. Captures use made-up data, offscreen.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close. Merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate; ask me if it collides.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-akf.1 devserve up`; otherwise use the launch owner docket-wordingpass. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-akf.1/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- Each listed item fixed or answered with a reason; before and after captures at 658 and 1198.
- The vocabulary table sent, his answer applied.
- README updated.
- A `## Try it` block for the owner.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

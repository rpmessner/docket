# Brief: docket-4bo.15

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-fartickets on feat/docket-4bo.15-far-ticket-views. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-4bo.15 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-4bo.15 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-4bo.15/report.md, not inside this worktree. Then run `hc send t1fx "[docket-4bo.15 report] ~/dev/utils/docket/builds/docket-4bo.15/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Remote slice 5: when a far machine is selected, its tickets are readable from here: project switch and All projects, Board, List, Graph, Timeline, Backlog, the ticket drawer and documents, all read from the far side, with pins, search and Back/Forward history kept per machine. This round: the read paths and their tests behind the existing views, and mockups of anything that looks different on a far machine for the owner to pick. No visible change is committed before his pick.


## Read first
- `AGENTS.md`; `tickets/docket-4bo.15.md` in this worktree; `docs/specs/remote.md` in full (slice 5, the read envelope, per-machine state rules, the empty and failure wording table), `builds/docket-4bo.9/report.md` and `builds/docket-4bo.12/report.md` in the main checkout `~/dev/utils/docket`.
- What exists: far Questions, Your steps, Go and Pull requests views in `crates/docket-window/src/machines/` (`decisions`, `transport`, `view`, `view/pull_cards.rs`), the remote read commands in `crates/docket-cli/src/remote.rs` and core; the local ticket views (`board`, `list`, `graph`, `timeline`, `backlog`, drawer, documents), pins, search and history.
- Your worktree starts from the far pull requests branch (pull request 185, not merged). Merge `origin/fix/docket-jei-colours-back` (the Herdr look, pull request 182, not merged) before you start: your captures must be in that look.
- Skills: `tight-spec` for the slice plan, `tdd`, `design-pack`, `ui-patterns` for empty, loading and failure states.


## Tickets
docket-4bo.15. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- First: a short slice plan in your first message back (`[docket-4bo.15 plan] ...`): which far reads already exist, which commands or fields are missing, what state is kept per machine and where, and what is visibly different from the local views (for example a machine line and read time, read-only drawers, missing actions, failure and stale states). Then proceed without waiting unless I answer.
- Core and CLI: far reads for tickets, projects and documents against controlled fixtures (temporary roots, fake transport), with stale, offline, changed-version and older-docket cases. No real far contact.
- Window: per-machine pins, search and history as a pure model first (switching machines restores each machine's place; nothing leaks between machines), then rendered tests at 658 and 1198.
- Design: everything a user sees that differs from the local views goes to the owner first. Render before/after at 658 and 1198 with made-up data and enough text to wrap; where there is a real choice, two treatments. Layout for the page and the files, because the owner picks on the design question card: `builds/docket-4bo.15/design.html` in the main checkout, images under `builds/docket-4bo.15/design/<option>/<change>/<change>-before.png` and `-after.png`, a separate Before file per option (the card refuses a reused file), both sides of a pair from the same fixture, state, width and capture path, at most 16 pictures in total. Send `[docket-4bo.15 design] <path>` and wait for the relay before committing visible changes.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 1390333a9c64dd49208908f6bcb0ff9200cd7286: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Far views are read-only for tickets in this slice: no Go, edit, park or close from here.
- Approval of pull requests stays on the far machine (docket-4bo.12); nothing in this slice writes an approval, a Go mark or an answer.
- Refer to the owner's other machine only as `work_mac` in fixtures, captures and text; no host names, account names or paths.


## Scope and boundaries
- Allowed: remote read code in `crates/docket-core` and `crates/docket-cli`, `crates/docket-window/src/machines/` and the minimal seams in the ticket views needed to give them a far source, tests and fixtures, `docs/specs/remote.md` for corrections.
- Other work nearby: docket-yye (right-click menus on the same views), docket-2jf (Work approvals label), docket-1cb (pull request card). Keep shared-file edits small and list overlaps.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under 100 lines.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window. Test data files are `.txt` or Rust, not Markdown outside the document layout. Never run owner flags from your shell; scratch setup lives inside tests.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close.


## Browser checks
Confirm every image path in `design.html` resolves. No preview service.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-4bo.15 devserve up`; otherwise use the launch owner docket-fartickets. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-4bo.15/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-4bo.15 docket-q-f65c49d697ae97a3 a3b184cfe0d50d3e68c87a50ea45363615891cf07b679670fa544cc1b51157ee In the machine strip


## Done when
- This round: far reads tested, the per-machine state model tested, the design page sent, the gate exits 0 with no visible change committed.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

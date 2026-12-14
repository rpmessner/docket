# Brief: docket-dnc.37.25

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-badges on fix/docket-dnc.37.25-picker-badges. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-dnc.37.25 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-dnc.37.25 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.25/report.md, not inside this worktree. Then run `hc send t1fx "[docket-dnc.37.25 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.25/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
The owner can see which projects need him without opening the project menu. Owner, 2026-12-14: "this global dropdown menu hides all the notification bubbles, i hate it". Since the picker (docket-dnc.37.5) replaced the row of repo buttons, only the selected and pinned projects show a badge in the top bar.


## Read first
- `AGENTS.md` and `tickets/docket-dnc.37.25.md` in this worktree; `tickets/docket-dnc.37.26.md` for the neighbouring complaint (not yours to build).
- `docs/specs/docket.md` decision 44 (project picker) and what a badge counts.
- `crates/docket-window/src/scope.rs` and the top bar; the picker's rendered tests.


## Tickets
docket-dnc.37.25. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` with rendered tests at 658 and 1198 with six made-up projects, three of which need the owner. `ui-patterns`, `ux-laws` (the point is recognition without a click) and `ux-critique` on your own captures.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 5cbda1c0f0e9ccdd28918cae932bd92ba20fa59a: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Every project that needs the owner (a nonzero badge) is visible in the top bar with its name and count, without opening anything, and clicking it selects that project. Projects that need nothing stay in the menu.
- The picker stays for choosing among all projects and All projects; this adds to it, it does not bring back a button for every repo.
- When they do not fit (658 wide, many projects), show as many as fit in order of count, then one "+N more need you" control that opens the menu, with the menu listing those first. No horizontal scroll, no wrapping to a second row.
- The selected project is not shown twice.
- What "All projects" scopes is docket-dnc.37.26, not this ticket.


## Scope and boundaries
- Allowed: `crates/docket-window/` and `docs/specs/docket.md`. Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Functions stay under the lint's 100 lines. Commit hooks must pass; never `--no-verify`.
- This is the owner's working desktop and it was overloaded today. Heavy commands run one at a time within your build, with `nice -n 19` and `CARGO_BUILD_JOBS=4`; no parallel test loops, no repeated full suites. Focused tests while working, the full gate once at the end. Do not put the ticket label on scratch terminals.
- Scratch windows follow AGENTS.md (workspace 15, silent, closed and checked before reporting). Never drive, capture or close the owner's own window. Captures use made-up data only.
- Sibling builds in `crates/docket-window`: docket-history (mouse back and forward: `history.rs`, `navigation.rs`), docket-timeline (`timeline.rs`, `timeline/`), docket-gostate (Go wording in the detail view, Board, Graph and Go tab). The Graph tab change (docket-dnc.37.24) is about to merge into the base. Keep to your own area where you can; expect small merges.
- The ticket file in this worktree is already the right version; do not copy ticket files from anywhere else.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-dnc.37.25 devserve up`; otherwise use the launch owner docket-badges. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-dnc.37.25/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- Rendered tests at 658 and 1198: three of six projects need the owner and all three are visible with counts without opening the menu at 1198; at 658 the overflow rule holds and nothing overlaps.
- Before and after captures (made-up data) in the build's evidence folder; spec decision 44 updated.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.
- A `## Try it` block for the owner.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

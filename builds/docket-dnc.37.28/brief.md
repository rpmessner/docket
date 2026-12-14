# Brief: docket-dnc.37.28

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-timeline on fix/docket-dnc.37.28-timeline-rows. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-dnc.37.28 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-dnc.37.28 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.28/report.md, not inside this worktree. Then run `hc send t1fx "[docket-dnc.37.28 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.28/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
The Timeline reads cleanly. The owner's screenshot (2026-12-14, pane about 830 px wide, "the timeline rendering looks off") shows a rail broken at every row gap, a marker floating mid-row away from the rail, titles cut at about 40 characters beside empty space, "Idle / Age  — / 0d" as a label with a dash, and stale actions (Still wanted, Backlog, Close as stale) on a ticket created the same day.


## Read first
- `AGENTS.md` and `tickets/docket-dnc.37.28.md` in this worktree.
- `crates/docket-window/src/timeline.rs` and `timeline/`, the stale rule in `docket-core` (`ages.rs`), and the Timeline's rendered tests.
- `docs/specs/docket.md`: the Timeline and stale decisions.


## Tickets
docket-dnc.37.28. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `diagnosing-bugs` first: reproduce each of the five defects with made-up tickets aged 0d, 1d, 10d and 40d at 658, 830 and 1198 and capture it. Establish what the marker's horizontal position is meant to say and why the 1d row lands mid-row.
- `tdd` with rendered tests; `ui-patterns` and `ux-critique` for the row. Read the rule for which rows get stale actions before changing it: it may be the data (file modification times) rather than the view.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 5cbda1c0f0e9ccdd28918cae932bd92ba20fa59a: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- One continuous rail through the list; every marker sits on a rail. If position along the row encodes time, there is a visible scale that lets the owner read it; if it cannot be made readable, drop the positional encoding and show the date or age in words. Say which you chose and why.
- Titles use the width available before truncating.
- Idle and age appear only when they have a value, in words (for example "idle 3 days, 12 days old").
- Stale actions appear only on tickets that meet the stale rule. If docket-r1l met it through a defect in the rule, fix the rule's input in `docket-core` (allowed for this) and say so.


## Scope and boundaries
- Allowed: `crates/docket-window/` and `docs/specs/docket.md`. Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Functions stay under the lint's 100 lines. Commit hooks must pass; never `--no-verify`.
- This is the owner's working desktop and it was overloaded today. Heavy commands run one at a time within your build, with `nice -n 19` and `CARGO_BUILD_JOBS=4`; no parallel test loops, no repeated full suites. Focused tests while working, the full gate once at the end.
- Scratch windows follow AGENTS.md (workspace 15, silent, closed and checked before reporting). Never drive, capture or close the owner's own window. Captures use made-up data only.
- Sibling builds running now, all in `crates/docket-window`: docket-graphfirst (Graph tab opens on a graph: `overview.rs`, `graph/`), docket-history (mouse back and forward: `history.rs`, `navigation.rs`), docket-timeline (Timeline rows: `timeline.rs`, `timeline/`). Keep your changes inside your own area where you can; expect small merges elsewhere.
- The ticket file in this worktree is already the right version; do not copy ticket files from anywhere else.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-dnc.37.28 devserve up`; otherwise use the launch owner docket-timeline. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-dnc.37.28/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- Rendered tests at 658 and 1198 with mixed ages: rail unbroken, markers on it, titles not cut while space remains, no stale actions under the threshold.
- Before and after captures with made-up data in the build's evidence folder.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.
- A `## Try it` block: what the owner opens and what he should see.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

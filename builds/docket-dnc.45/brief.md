# Brief: docket-dnc.45

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-nogap on feat/docket-dnc.45-no-undecided. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-dnc.45 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-dnc.45 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.45/report.md, not inside this worktree. Then run `hc send t1fx "[docket-dnc.45 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.45/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
An open ticket is always either Go (direct or inherited) or in Backlog. Owner, 2026-12-14: "I still see tickets that are not marked go, and not in the backlog, this SHOULD NOT BE POSSIBLE". Today the spec has a third state, Undecided, and new tickets are born in it. Also from the owner the same day: a Graph showing a Ready ticket with Go whose dependants were all Done "seems illegal".


## Read first
- `AGENTS.md` and `tickets/docket-dnc.45.md` in this worktree, including its note.
- `docs/specs/docket.md` around lines 540-610: Go, inherited Go, Undecided, Bring back, `ready --unmarked`, stalled blockers.
- `crates/docket-core`: ticket creation, status changes (`update`, `close`, reopen), go marks and `check`; `crates/docket-cli` for `new`, `update`, `ready`; the window's Go tab grouping and the Backlog actions (Bring back, Backlog, Still wanted).
- `docs/coordinator.md`: closing a ticket on a build branch.


## Tickets
docket-dnc.45. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the core seam: a table of every route that creates or changes an open ticket (CLI `new`, `update --status`, reopen, Bring back, removing a direct Go mark, removing an epic's Go mark, closing the epic, moving a ticket to another parent, the window's actions) with the resulting state; write the test that tries each route and fails where Undecided results today.
- `principles` (state-machine-skeleton: the ticket's decision state and its transitions as a table; make illegal states unrepresentable where the file format allows). `codebase-design` for where the rule lives (core, not each caller).

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against adba5099008060403afbdafd38f49d23fab1415a: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- A new ticket that inherits no Go is created in Backlog. No forced choice at creation. `docket new` says which it did in its output.
- Any route that would leave an open ticket without Go puts it in Backlog instead, with a dated note saying why (for example removing an epic's Go mark parks its children that have no direct mark). Bring back without an approved epic stays in Backlog and says so; it no longer "returns to Undecided".
- Marking Go on a Backlog ticket brings it out of Backlog.
- The file format does not change: Backlog is the existing deferred status.
- Existing Undecided tickets: `docket check` reports each as a warning naming the fix, and one explicit command (name it to fit `docket help`) parks them all in the current repo with a dated note. It is run per repo by that repo's coordinator; this build runs it nowhere except scratch repos and never touches other repos.
- `docket ready --unmarked` stays, documented as "should be empty", so the invariant can be checked.
- Closing on a build branch: closing a ticket in a linked worktree must not make the main checkout show it open without Go. Keep the Go mark until the main checkout's own ticket file is closed (the mark is cleared when the main checkout sees the closure, or by the existing clean-up of stale marks). State what you chose and what `check` reports meanwhile.
- A closed ticket with an open blocker: `docket check` warns, naming both. The window shows such a blocker as "in review" in the Graph and Board, not Ready. Wording only in the window; keep it small.
- Go marks are owner records. Nothing here lets an agent set or clear one beyond what agents may do today; the guard and the owner flag rules are unchanged.


## Scope and boundaries
- Allowed: `crates/docket-core/`, `crates/docket-cli/`, `crates/docket-window/` (Go grouping, Backlog actions, the in-review wording), `docs/specs/docket.md`, `docs/coordinator.md`, `README.md`. Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Functions stay under the lint's 100 lines. Commit hooks must pass; never `--no-verify`.
- Tests use scratch repos at literal paths and never the real user config, the real go store of this clone, or other repos' tickets.
- This is the owner's working desktop and it was overloaded today. Heavy commands run one at a time within your build, with `nice -n 19` and `CARGO_BUILD_JOBS=4`; no parallel test loops, no repeated full suites. Focused tests while working, the full gate once at the end. Do not put the ticket label on scratch terminals.
- Scratch windows follow AGENTS.md (workspace 15, silent, closed and checked before reporting). Never drive, capture or close the owner's own window. Captures use made-up data only.
- Sibling builds in `crates/docket-window`: docket-history (mouse history), docket-badges (top bar), docket-gostate (wording of direct Go, inherited Go and no Go in every view: coordinate through me if your wording changes collide; after this ticket "no Go" on an open ticket means Backlog), docket-allprojects (ticket views across projects). Merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate.
- The ticket file in this worktree is already the right version; do not copy ticket files from anywhere else.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-dnc.45 devserve up`; otherwise use the launch owner docket-nogap. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-dnc.45/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- The route table is in the report with before and after states, and a test tries each route; none yields an open ticket outside Go and Backlog.
- In a scratch repo with Undecided tickets, `check` warns, the park command fixes them and `ready --unmarked` is then empty.
- A scratch linked-worktree test shows a branch-side close no longer makes the main checkout show the ticket open without Go.
- `check` warns on a closed ticket with an open blocker; a rendered test shows the in-review wording.
- Spec decisions on Undecided rewritten; `docs/coordinator.md` close-out steps updated if they change.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.
- A `## Try it` block for the owner: commands in a scratch repo, and what he should stop seeing in the window.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

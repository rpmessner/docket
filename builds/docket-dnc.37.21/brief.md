# Brief: docket-dnc.37.21 — One owner decision per open ticket; undecided is always on the Go tab

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-decision on fix/docket-dnc.37.21-one-decision. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.37.21 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.21/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.37.21 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.21/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 2746532cf1abb56f68b0ad63b903c278dfdcae05 (feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never drive or capture Ryan's own window; never read or write his real config or data folders. Scratch repos with separate XDG config, data and runtime folders at literal paths.
- One commit per shell command where lint configuration differs; plain add-then-commit lines are fine. Stage a merge resolution in its own command before committing.
- A safety hook refuses owner actions unless the target is plainly a scratch git repository outside the owner's config. No shell variables or command substitution in paths. For any PTY probe set SHELL=/bin/sh.
- The same hook refuses a shell script that writes a file when it cannot tell the destination. Write files with your file tool, or one literal destination per command.
- Never write to another repo. The form-engine tickets named in the ticket are evidence only: rebuild their shape in a fixture.

## Goal
The owner must never again find an open ticket he has not decided on that no screen asks him about, nor one that is both Backlog and Go. The ticket (in this worktree, uncommitted: commit it first) quotes him, names the four real cases and the cause, and is the scope.

## What exists
- `Repository::waiting_go` (docket-core) lists tickets with graph state Ready and no `go_source`; `go_source` walks to an epic with Go. The Go tab count is its length ("a count here promises a Mark go button").
- Backlog is `Status::Deferred`, set by `Triage::Park`; Go is `Ticket.go: Option<GoMark>`. Nothing ties them together.
- docket-fsm and the repo's state-machine rule: tables as data, pure step.

## Decisions already made
- One sum type for the owner's decision on an open ticket, built once at load from the stored fields: Undecided, Go { own or inherited from which epic }, Backlog { since, reason }. File format unchanged. Make the raw fields private to the loader/writer so readers cannot bypass it; if the lint floor or module layout makes full privacy impossible, say exactly which reader remains and why.
- Stored contradiction (deferred + Go mark): on load, Backlog wins for display and pickup (a backlogged ticket is never dispatched), and `docket check` reports it with the owner command that resolves it. Writes: Park clears the ticket's own Go mark; Mark go on a Backlog ticket is refused with "Bring it back first" unless the existing Bring back flow already sets Go, in which case keep that and document it. Put the three owner actions in one table in the spec.
- Go tab rows: every Undecided open ticket that is not a container epic (an epic with open children), in any graph state. Order: ready first as today, then "Not ready yet" with one line saying what each waits on (blocker titles, or "building"). Mark go and Backlog on every row; Mark all applies to the ready group only, as today, unless you find it already covers all: say which. The tab badge equals the row count.
- Marking Go on a blocked ticket is already legal by command line (form-engine has such tickets); confirm `mark_waiting` allows it or extend it.
- Invariant, property-tested over generated repos: every open non-container ticket is exactly one of Undecided-and-listed, Go, or Backlog; no ticket is two.
- Captures at 658 and 1198 of the Go tab with both groups; ux-critique them: the second group must not read as an error.
- No lint or protected file changes. Spec decision and README.
- Out of scope: epics' own Go rules, pickup holds, capacity numbers beyond reading the new type.

## Skills
principles (state-machine-skeleton, make-illegal-states-unrepresentable if listed); tdd; ui-patterns; ux-critique; verify-before-claiming; code-review against the base: Standards, Spec, Risk (owner records and what gets dispatched).

## Done when
Every acceptance box holds with evidence; `scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path (later rounds report-r2.md and so on): the type, the action table, what the fixture showed before and after, every reader moved and any left, captures, tests, commit SHAs, gate tail, a Try it block. Then send the path.

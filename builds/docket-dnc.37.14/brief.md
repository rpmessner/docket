# Brief: docket-dnc.37.14 — Backlog: one place to park tickets, with its own tab

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-backlog on feat/docket-dnc.37.14-backlog. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.37.14 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.14/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.37.14 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.14/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: fe937dd5061a5f47bdc7c907147437e74f3622e7 (the split desk branch feat/docket-dnc.37.3-split-desk, which now holds the divider, coordinator routing and the Go tab; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
The owner can park a ticket in a Backlog, where it stops appearing in Ready, Go and the Board columns, and can later find it on a Backlog tab and bring it back, approve it, close it as stale, or open it to re-think it. His words: "a formal backlog section where we can park things and they don't show up in go either, but we can go and view them and pick them out of the backlog if we wanna start running them or re-think/re-work/re-design them if they're stale". He chose option A in question docket-q-b56ad8ff2b918ec6: read it with `docket question show` from the main checkout /home/rpmessner/dev/utils/docket.

## Read first
AGENTS.md; `docket show docket-dnc.37.14` (the ticket file is in this worktree, uncommitted: commit it with your first commit); docs/specs/docket.md (the deferred status, decision 33 Go store and not-now, decision 34 triage edits are record); the Go tab code and its build record at /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.13/ (report.md, report-r2.md); the Timeline triage code (Defer); the layout machine in crates/docket-window/src/desk.rs and navigation.rs.

## Decisions already made
- Backlog is the existing deferred status under a new name in every label, help text and document. Do not add a status. The stored value in ticket files stays as it is (no migration of the record); only the words shown change. `--json` output keeps the stored value.
- A fifth ticket tab, Backlog, after Timeline: parked tickets of the selected repo, oldest-parked first, each with id, title, parent epic, when it was parked and the reason if one was given. Its count shows on that tab only; never on the repo button, never in Decisions.
- Row actions: Bring back (status returns to open; it then appears in Go if unmarked), Mark go (bring back and set the Go mark, one receipt, one Undo that reverses both), Close as stale (the existing triage close with its reason), title opens the ticket in the reading pane and Close returns to the Backlog tab.
- Go rows: Backlog replaces Not now. Remove Not now, Show hidden and Bring back from the Go tab, the not-now store, its CLI and its check rules, and the decision 33 text about it. A leftover `docket/not-now` folder in a git folder is ignored (never an error, never a warning); do not delete it.
- Timeline: Defer becomes Backlog, same action.
- Parking takes an optional one-line reason: inline field on the row after clicking Backlog, Enter or a Park button confirms, Escape cancels, empty is allowed. Stored with the date the way triage already records its edits (decision 34); if triage has no place for a reason, add a note line to the ticket. No floating card or modal.
- Owner check on every write, as Go marks have. Command line: follow the existing triage verb's style (a park verb and a bring-back verb with --owner, a list with --json). Wire state reports the backlog list and count per repo.
- Parking edits the ticket file in the main checkout and leaves it uncommitted for the coordinator: that is accepted (decision 34).
- State: declare the row machine as a table (Idle, Reason, Writing, Done, Failed) with a pure step, as go.rs does.
- Empty state: one plain sentence saying nothing is parked and how to park (from Go or Timeline).
- Ask the coordinator before changing anything the ticket and these decisions do not cover that the owner would see.

## Scope and boundaries
No lint or protected file changes (lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml, crates/docket-platform/tests/boundary.rs). Scratch windows only on workspace 15 silent with isolated XDG_RUNTIME_DIR, XDG_STATE_HOME and XDG_CONFIG_HOME, closed and verified afterwards; never drive or close the owner's window. Fixture repos only in captures.

## Skills
tdd at the core repository seam and the rendered pointer tests (named hits, not pixel positions); ui-patterns for copy and the empty state; verify-before-claiming; code-review on your diff against the base: Standards, Spec, Risk (ticket files are the record).

## Done when
Every acceptance line in the ticket holds; rendered tests cover park from Go with and without a reason, park from Timeline, bring back, Mark go with Undo, close as stale, title then Close returns to Backlog, a parked ticket absent from Ready, Go and the Board, and per-repo state; captures bl-*.png at 658, 1198 and wide (Backlog tab with rows, empty, the reason field, a Go row showing Backlog); `scripts/gate.sh` exits 0; `docket check` valid.

## Report back
At /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.14/report.md: what changed, a Try it block, review findings per axis, captures, what was not verified, commit SHAs, gate tail. Then send the path.

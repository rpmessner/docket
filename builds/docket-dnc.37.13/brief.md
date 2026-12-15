# Brief: docket-dnc.37.13 — A Go tab in Decisions

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-gotab on feat/docket-dnc.37.13-go-tab. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.37.13 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.13/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.37.13 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.13/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: cfddb992d4a93e231d53ddd24e98bc0fa06a009e (the split desk branch of open pull request 67, with the divider and Timeline triage merged, plus this ticket; this work is stacked on it; you are already on the branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
New and waiting tickets come to the owner: a Go tab beside Questions and Pull requests lists what is waiting for his Go in the selected repo, and every repo button shows how many. Read `docket show docket-dnc.37.13` and question docket-q-93ddea9e246364f5.

## Read first
AGENTS.md; the ticket and question; spec decision 33 (live steering lives in the git folder) and the Go store code (marks, epic inheritance, batch with preview/confirm/Undo, owner rule, the watch); readiness with stale claims (`stale_claim`); the decision pane's navigation table, tabs with inline counts (`Theme::counted_inline`), the repo button's two corner counts (`Theme::counted`), the ticket reading in the right pane, per-repo view state (round 4); /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.3/report-r4.md and report-r5.md; the Graph's batch control as the house pattern for Mark all go.

## Decisions already made
- The list: tickets of the selected repo that are ready (including stale claims, labelled as such), have no direct Go mark, and are not covered by an ancestor epic's mark. Epics themselves are listed only if they have no open children. Newest first by created date, then id. One definition in core, shared by the CLI (`docket ready --unmarked --json`) and the window.
- Row: id, title (click opens the ticket reading; the Go tab is what Close returns to), parent epic title in muted text, filed date as an age ("today", "3d"), and the first sentence of the ticket body's first section as the why, one line with an ellipsis. Two buttons at the row's right: Mark go, Not now. Rows must hold at a 300 px pane (buttons drop under the text there); check 300, 360, 420 and the default split.
- Mark go uses the existing owner write to the store, shows a receipt in the row with Undo, and the row leaves the list on the next reload. Mark all go at the top reuses the batch machine (preview on hover, confirm, Undo), scoped to the visible list.
- Not now is live steering: a file per ticket under `<git common dir>/docket/not-now/` holding the ticket file's content hash at the time; the row is hidden while the hash matches, and returns by itself when the ticket changes. "Show hidden (n)" toggles them in, each with Bring back. Owner path only; `check` validates and cleans entries for closed or missing tickets as it does for marks. Add it to decision 33's text and the README.
- Counts: the tab label carries its count inline. The repo button gains a third count for tickets waiting for Go. Three corner badges on a small button is too many: redesign the button's counts as one compact inline group after the repo name (question, pull request, go, each with its existing colour and a distinct go colour from the theme, zero counts omitted), and check the repo strip with four repos at 658 px and 1198 px. Update the two existing badge click targets (a count opens that repo on that tab) and add the third.
- State: extend the decision pane's navigation table (Go, and reading opened from Go) and the row's small machine (Idle, Writing, Done with receipt, Failed) as tables; no ad hoc flags.
- Empty state: "Nothing is waiting for your Go." plus "n already marked" when there are marks. No floating elements.
- Wake-ups are unchanged: marking from this tab fires the same notice as marking anywhere.
- A sibling build (docket-dnc.40) is changing how notices find a coordinator and adds a warning mark to the repo button: leave room in the inline group for it and expect a merge.
- Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml, crates/docket-platform/tests/boundary.rs.

## Skills
tdd (core list rules incl. epic cover and stale claim; CLI; rendered pointer tests: mark, Undo, not now and return on change, mark all with Undo, badge click, reading Close returns to Go, per-repo state); ui-patterns for copy; ux-critique on captures at 658, 1198 and wide and at the pane minimum; verify-before-claiming; code-review (Standards, Spec, Risk: owner-only writes) against the base.

## Done when
Acceptance in the ticket; `scripts/gate.sh` passes; scratch window on workspace 15 silent with scratch runtime, state and config, closed and verified.

## Report back
The list rule as built, the tables, what the repo button became and why, tests, commit SHAs, gate tail, captures under /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.13/evidence/. Then send the report path.

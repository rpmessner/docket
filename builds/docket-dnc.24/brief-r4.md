# Brief: docket-dnc.24 — Triage actions on the Timeline

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-triage on feat/docket-dnc.24-timeline-triage. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.24 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.24/report-triage.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.24 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.24/report-triage.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 3bc29d43e891c1fe5297b53c081a5a169d148385 (current main, which includes the Go store and decision 33; you are already on the branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
From a Timeline row the owner can say what should happen to a stale ticket: Still wanted, Defer, or Close as stale. He chose this in question docket-q-a5a6dd151d31c9d0 (read it). Read `docket show docket-dnc.24`.

## Read first
AGENTS.md; the ticket and question; spec decision 33 (the record is files in git; live steering is files in the git folder) and the decisions on what the window may write (answers; go marks) and the owner rule; the Timeline screen and its row; how the window writes an answer today (lock, atomic write, receipt, failure reason, reload) and how the coordinator is told; `docket note`, `update --status`, `close --reason` in core; which statuses exist (is there a deferred status? if not, see below).

## Decisions already made
- These are edits to the record, so they are ticket file writes in the checkout, through the same core functions the CLI uses, by the owner path only. They are uncommitted until the coordinator carries them into a pull request, like answers. Add a numbered spec decision saying the window may make exactly these three ticket edits and why they are record, not steering.
- Still wanted: adds a dated note "still wanted" by the owner; the Timeline's idleness resets from that note.
- Defer: if a deferred status exists use it; if not, do not invent a status in this slice: add a `deferred` label and a dated note, and make the Timeline sort deferred tickets last with a muted style. Say which you found.
- Close as stale: closes with reason "stale" after one confirm step in the row (a second click on a changed button, not a modal). Refused for a ticket with open children or a live build, with the reason shown.
- Each action shows a receipt in the row with Undo while the window stays open (Undo restores the file's previous content exactly, only if unchanged since), and a failure reason on a refused write. One notice to the repo's coordinator per action, through the existing notice sender: "[docket] triage: <id> <action>".
- Buttons appear on hover or keyboard focus of a row, and always for the selected row; they must fit at the narrow width without wrapping (icons with text labels on focus are acceptable; check the capture). The CLI gets the same three as `docket triage <id> still-wanted|defer|close-stale --owner` with JSON output, and `docket triage --list` (no owner needed) listing tickets by idleness: the window calls the same core functions.
- State machine: a row's triage state as a table (Idle, Confirming, Writing, Done with receipt, Failed) with a pure step.
- A sibling branch reworks the window into two panes (pull request 67, branch feat/docket-dnc.37.3-split-desk): the Timeline will sit in the left pane, so keep to the Timeline's own files and expect a merge.
- Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml, crates/docket-platform/tests/boundary.rs.

## Skills
tdd (core and CLI first, then rendered pointer tests per action, refusal, Undo, notice once); ui-patterns for the receipts and refusal copy; ux-critique on captures; verify-before-claiming; code-review (Standards, Spec, Risk: a second write path from the window) against the base.

## Done when
Acceptance of the ticket's triage line; `scripts/gate.sh` passes; scratch window on workspace 15 silent with scratch runtime, state and config (no real coordinator woken), closed and verified.

## Report back
The table, the spec decision text, what Defer does and why, tests, commit SHAs, gate tail, captures under /home/rpmessner/dev/utils/docket/builds/docket-dnc.24/evidence/ prefixed triage-: a row with buttons, confirming, receipt with Undo, a refusal, narrow width. Then send the report path.

# Brief: docket-dnc.37.11 — Interaction log records Mark all go and its Undo

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-golog on fix/docket-dnc.37.11-log-batch-go. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.37.11 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.11/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.37.11 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.11/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 66cdfd0c992630d0e21d92049ce82e206b360b7c (current main plus this ticket; you are already on the branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
The window's interaction log shows every use of the Graph's batch go controls and their Undo. Read `docket show docket-dnc.37.11`.

## Read first
AGENTS.md; the ticket; docket-wire's `Detail` enum and how the single Go is recorded (a navigation transition with event Go); crates/docket-window/src/graph/batch.rs and where its actions run; the journal writer and `docket ui events` with its summary; the spec's section on the interaction log (what may and may not be recorded: no typed text).

## Decisions already made
- Two new log details in docket-wire, named for what happened: a batch go (scope: epic or all; the epic id when scoped; count; ticket ids) and a batch undo (count; ticket ids). A failed batch is recorded with its reason and a count of zero marked. Follow the existing serialisation style; old log lines must still parse.
- Recorded where the write result is known, not at the click, so the log says what actually happened.
- The summary counts them alongside the single Go events.
- No behaviour change to the controls. A sibling build is reworking the window's panes (branch feat/docket-dnc.37.3-split-desk): keep edits to shared view code minimal.
- Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml, crates/docket-platform/tests/boundary.rs.

## Skills
tdd (the existing rendered batch tests are the seam: assert the journal's records there); verify-before-claiming; code-review (Standards, Spec, Risk: wire format) against the base.

## Done when
Acceptance in the ticket; `scripts/gate.sh` passes; no scratch window needed unless you want one (workspace 15 silent, closed and verified).

## Report back
The two record shapes as JSON lines, tests, commit SHAs, gate tail. Then send the report path.

# Brief: docket-dnc.27 — Answer notices reach the asking terminal only some of the time

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-notice on fix/docket-dnc.27-answer-notice. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.27 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.27/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.27 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.27/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 670a0338e8bf130593131104e226415c9a6329a3 (branch chore/remove-interim-view).

## Goal
Find, by reproduction, why four of five answer notices never reached the asking terminal, and fix it.

## Read first
AGENTS.md; `docket show docket-dnc.27` (times and ids); docs/specs/docket.md decision 22b (the notice is the one allowed write towards Herdr: best effort, never blocks or undoes an answer) and the question state table; crates/docket-core/src/herdr.rs and question.rs; where docket-window and docket-cli perform the Notify effect; `hc --skill` and `hc send --help` (delivery semantics to a busy versus idle terminal, exit codes, timeouts); ~/.local/state/docket/events.jsonl around 2026-12-13T17:21 to 17:30 UTC (read only).

## Facts
All five questions have asked_by.address "t1". The one that arrived (docket-q-68df0813e603dcf5, 17:24:17) came while t1 was mid-turn, as "[docket question <id>] answered \"accept\"". The four that did not: 17:21:38, 17:26:16, 17:26:32, 17:30:15. The window process had been restarted several times that day; the answers came from one long-lived window. Do not assume the cause: candidates include the deadline on the hc call, the window's environment (HC_TERMINAL_ID or socket variables inherited from whoever launched it), a notice attempted before publication finished, dropped errors, or Herdr's own delivery to an idle agent.

## Authorized
You may start scratch terminals of your own with `hc run` (for example one running `cat`, and one idle pi or shell) as notice targets, and remove only those. Never send test notices to t1 except one final confirmation, labelled as a test, after the fix. Never answer Ryan's real questions; use a scratch repo and scratch window (isolated XDG_STATE_HOME; for the docket window an isolated XDG_RUNTIME_DIR breaks hc, so think about which process needs which environment and say what you did). Never run `hc` itself with XDG_RUNTIME_DIR changed.

## Decisions already made
- A failed or timed-out notice is recorded (interaction log entry with the reason, and a small "notice not delivered" mark on the answered card or receipt), never silent, never blocking, never retried forever (at most a bounded retry if the cause is transient).
- Another build (docket-dnc.25) is changing the Questions cards: keep window edits minimal. Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml.

## Skills
diagnosing-bugs (reproduce first, end to end); tdd for the fix; verify-before-claiming; code-review (Standards, Spec, Risk) against the base.

## Done when
The failure is reproduced and explained with evidence; after the fix an answer, a request for evidence and a reopen each reach an idle and a busy scratch asker; `scripts/gate.sh` passes.

## Report back
Cause with evidence, what changed, test output, what stays unproven, commit SHAs, gate tail. Then send the report path.

# Brief: docket-dnc.37.3 round 4 — Remove the pinned reading

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-split on feat/docket-dnc.37.3-split-desk. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.37.3 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.3/report-r4.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.37.3 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.3/report-r4.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 8fceaa75fa0f95d07585b528f5f7e063c71180f4 (your round 3 merged with main, plus a coordinator fix to the stale-claim wake test). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
The owner saw the pinned card ("Reading <repo> · List now shows <other repo> … Dismiss") after changing repo and said: "I'm not sure what this floating card is on the left, it seems to be blocking the content underneath: is it like a notification? if we have notifications they should go in their own notification drawer that can be opened/closed, or just rely on the OS native ones". The pin was a coordinator default from round 1; it reads as an unexplained notification and covers content. Remove it.

## Decisions already made
- No pin of any kind (question, pull request, ticket, document). Changing repo shows that repo: the left pane its ticket view, the right pane its Questions or Pull requests (whichever tab was selected), nothing carried over, nothing floating, no Dismiss. An open reading of the old repo simply closes.
- Nothing typed is lost: a written answer in progress is kept per question for the life of the window and is there again when the owner returns to that repo and question (if drafts are already kept per question, show the test; if not, add it). Each repo remembers its own decision tab, open card and scroll, and its ticket view state, and restores them when the owner switches back.
- Remove the pin's states, snapshot data, rendering, tests and README text; do not leave dead code. Update the round 2 regression (card open in repo A, switch to B, approve B's pull request) to run without a pin, and add: switch back to A and the same card is open at its scroll.
- docket shows no in-app notifications; it uses the desktop's own. Check nothing else floats over content in either pane (receipts and failure lines sit in the layout, not above it); say what you found.
- `ui state` loses the pin fields if any; keep the wire reader tolerant of old lines.
- A sibling build is merging this branch into the divider branch: keep changes to pane sizing nil.

## Skills
tdd; ux-critique on captures at 1198 x 689 and narrow after a repo change; verify-before-claiming; code-review (Standards, Spec) against the base.

## Done when
The above; `scripts/gate.sh` passes; scratch windows on workspace 15 silent, closed and verified.

## Report back
What was removed, how per-repo state is restored, tests, commit SHAs, gate tail, captures under /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.3/evidence/ prefixed r4-. Then send the report path.

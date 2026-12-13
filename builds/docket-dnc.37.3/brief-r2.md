# Brief: docket-dnc.37.3 round 2 — the Pull requests screen is broken in the split layout

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-split on feat/docket-dnc.37.3-split-desk. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.37.3 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.3/report-r2.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.37.3 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.3/report-r2.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: c54a3b2682a2b75465afc6fdfe14ca745a068c52 (your earlier work, merged with main including Mark all go, plus the coordinator's tab count fix; you are a fresh session on the same branch and worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
The owner tried the split desk in his window and said of Pull requests: "this whole screen seems kinda broken", then "I can't seem to navigate to the pull requests page for docket to accept the last one". Pull requests is where he approves merges: it must be at least as easy as before the split. Fix it by finishing the move this slice deferred: Pull requests lives inside the decision pane (ticket docket-dnc.37.4, now folded into this pull request), and the full-window "parked" mode goes away.

## Evidence, read first
- /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.3/evidence/owner-pulls-broken.png: his window (1198 px wide). The selected repo is docket, the Pull requests tab is selected, yet the screen shows a pinned "Reading form-engine · List now shows docket" with another repo's pull request description as raw Markdown source across the full width, and no list of docket's pull requests anywhere: he could not reach the one waiting. The two tab groups' rules stop short of the window edge, leaving a gap.
- /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.3/evidence/scratch-pulls-wide.png: at 2536 px the Pull requests content is a centred column while the tab groups sit at the far left with short rules: the page reads as two unrelated layouts.
- His first report: "the selected tab underline is above the notification number circle" (the count badge sat on the underline). The coordinator fixed that in the last commit on this branch by putting tab counts beside the label (`Theme::counted_inline`): keep it, and check it at narrow widths and with two counts on the narrow Decisions toggle.
- `docket show docket-dnc.37.4`, the round 1 brief /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.3/brief.md (its decisions still hold except where this brief changes them) and your predecessor's report /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.3/report.md.

## Decisions already made
- Pull requests renders in the decision pane, like Questions: the heading row with the host link, the list, Approve with its receipt and failure reason, Refresh, and the pull request card (rendered Markdown and images, as before the split) opening within the pane. Remove the parked full-window mode and its state. If a card needs more room, it may take the pane's full height; it does not take the ticket pane.
- Each pane keeps its own view, scroll and selection when the other changes and when the decision pane switches between Questions and Pull requests.
- The pinned reading after a repo change is kept as a small, clearly bounded card at the top of the pane with Dismiss, never the whole screen; under it the destination repo's own list is visible and usable at once. A pinned pull request shows its title, repo and number and a link to open it, not its description as raw source. Any Markdown shown anywhere goes through the existing Markdown renderer.
- Changing repo with the Pull requests tab selected must always show that repo's pull requests. Add the test the owner's case describes: a card for repo A open, switch to repo B, B's waiting pull request is visible and Approve works.
- The two tab groups read as one continuous bar across the window with the pane divider aligned to it; no stray short rules. In narrow mode the toggle replaces the group titles as before.
- Walk every screen in a scratch window at 1198 x 689 (the owner's size), about 2536 wide, and narrow, in both themes if cheap, and fix what looks off before reporting: alignment, clipped text, wrapped buttons, empty gaps. Be picky; say what you saw.
- Approvals path is the bar: from any state, reaching a waiting pull request for the selected repo and approving it is at most two clicks.
- Control interface: `pulls` now targets the decision pane; `ui state` reflects it; update the README section.
- Protected files and the other standing limits are unchanged. Main's Mark all go is merged in: its Graph controls must still work in the ticket pane beside the decision pane.

## Skills
tdd for the regression above and the pane state; ux-critique on your own captures at the three widths; verify-before-claiming; code-review (Standards, Spec) against the base.

## Done when
The owner's two captured failures cannot be reproduced; acceptance of docket-dnc.37.3 and docket-dnc.37.4 holds; `scripts/gate.sh` passes; scratch windows on workspace 15 silent, closed and verified.

## Report back
What was wrong and why (state and layout causes, not symptoms), what changed, tests, commit SHAs, gate tail, and captures under /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.3/evidence/ prefixed r2-: pulls list beside each ticket view, a card open in the pane, the pinned card after a repo change with the destination list under it, narrow in both toggle positions, 1198 wide and 2536 wide. Then send the report path.

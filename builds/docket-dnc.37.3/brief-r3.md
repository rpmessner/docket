# Brief: docket-dnc.37.3 round 3 — A ticket opens in the right-hand pane

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-split on feat/docket-dnc.37.3-split-desk. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.37.3 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.3/report-r3.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.37.3 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.3/report-r3.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 66c8928a3a308f20a3f792be270363f19cdcd9bc (your round 2 work merged with main, which now has the Go store: marks live under the git folder, and the legacy go fields were removed from this branch's ticket files). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
The owner tried round 2 and said: "I'm not a big fan of how when you click on a ticket in one of the left-hand views it ends up taking over the entire left-hand side; maybe instead the content should take over the right hand side with a close button that returns the right to the questions/prs view". Do that: the left pane is for finding (Board, List, Graph, Timeline stay visible and keep their place), the right pane is for reading and deciding.

## Decisions already made
- Clicking a ticket in any left view opens it in the right pane as a reading that covers the pane's content, with a header row: the ticket id and title, and Close. Close (and Escape) returns the right pane to exactly what it showed before: Questions or Pull requests, the same card open, the same scroll. The Decisions tabs stay visible above the reading and clicking one also closes it and goes there.
- The left view does not change: same scroll, same Graph pan and zoom, and the opened ticket is marked as selected in the Board, List, Graph and Timeline. Clicking another ticket replaces the reading in place (one reading, no stack); Close still returns to the decision view, not the previous ticket.
- Everything the drawer did stays reachable in the reading: Mark go and clear, links to blockers and children (they open in the same reading, with a Back within the reading for that chain only if the drawer had one today; keep today's behaviour), documents and evidence (a document opened from a ticket replaces the reading and its Close returns to the ticket), a ticket's question link (goes to that question in the decision view).
- The pinned reading after a repo change applies to a ticket reading the same way: small card with the id, title and link, the new repo's decision view under it.
- Focus tickets (decision pane hidden): opening a ticket brings the right pane back with the reading; closing it returns to Focus tickets. Narrow mode: the reading takes the single column with Close returning to the ticket view at its scroll position, as the drawer does now.
- This is state: extend the decision pane's navigation table with the ticket and document readings and their return targets, declared as data; no ad hoc flags. Keep the layout table as it is unless a state is truly missing, and say why.
- The control interface keeps `select <ticket id>` and `close`; `ui state` shows the reading and what Close returns to. Update the README.
- The count badges, Approve path (two clicks from anywhere) and the round 2 regressions must still hold. A sibling build (branch feat/docket-dnc.37.12-drag-divider, stacked on this branch) is adding a draggable divider: do not fix the pane widths in new places.
- Protected files and the other standing limits are unchanged.

## Skills
tdd (pointer tests: open from each of the four views and the left view's scroll/pan is unchanged; Close restores Questions with an open card and its scroll, and Pull requests likewise; replace by a second ticket; from Focus; narrow; repo change pin); ux-critique on captures at 1198 x 689, wide and narrow; verify-before-claiming; code-review (Standards, Spec) against the base.

## Done when
The above holds; `scripts/gate.sh` passes; scratch windows on workspace 15 silent, closed and verified.

## Report back
The navigation table as changed, what the drawer code became (removed or reused), tests, commit SHAs, gate tail, captures under /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.3/evidence/ prefixed r3-: a ticket open beside each of the four views, a document from a ticket, after Close, Focus, narrow, pin. Then send the report path.

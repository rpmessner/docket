# Brief: docket-dnc.37.3 — Split desk: a docked Questions pane beside the ticket views

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-split on feat/docket-dnc.37.3-split-desk. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.37.3 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.3/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.37.3 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.3/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 98bb7a8b724b9c0bea0a200cbb9b013a65b1e43d (current main; you are already on the branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
The window becomes two panes: ticket views on the left, a decision pane on the right showing Questions, each scrolling and navigating on its own. The owner chose this direction (concept B) and set this ticket to go. Read `docket show docket-dnc.37.3` (the contract) and `docket show docket-dnc.37`.

## Read first
AGENTS.md; both tickets; notes/2026-12-13-research-navigation-concepts.md section B (structure, critique, costs) and the workflows note beside it; the mock-up /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.1/evidence/concept-b.html with its captures concept-b-*.png (behaviour and layout reference, not code to port); the window's navigation table and state table, bottom bar, Questions screen and its cards, drawer, evidence viewer, the Board and List from docket-dnc.37.2; spec docs/specs/docket.md on navigation and view state; house skills ui-patterns and ux-critique; the principles skill's state-machine-skeleton.

## Decisions already made
- Layout: ticket pane about 65% and decision pane about 35% of the width, a fixed split for now (no drag handle). Navigation is grouped and sits with its pane: "Tickets" Board, List, Graph, Timeline over the left pane; "Decisions" Questions (Pull requests arrives in docket-dnc.37.4: until then Pull requests stays reachable as a full-width view from the Decisions group, clearly, so nothing is lost) over the right pane. The old flat bottom bar goes; the builds strip stays where it is.
- Pane selection uses an underline or similar, never the same fill as an action button (the mock-up's critique).
- "Focus tickets" in the ticket pane's header hides the decision pane and gives the ticket view full width; the same control brings it back; the hidden pane's badge counts stay visible.
- Narrow windows: below 860 logical pixels show one pane with a persistent Tickets / Decisions toggle; each pane remembers its view, scroll position and selection. (Default chosen by the coordinator; the owner will correct it in the window.)
- Changing repo while a decision is open: the open question card, evidence or drawer stays until the owner dismisses it, labelled with its repo, and the pane says the list behind it now shows another repo. Never silently replace what he is reading. (Also a coordinator default.)
- The drawer and evidence viewer open over the pane they belong to: ticket drawer over the ticket pane, question evidence over the decision pane, so the other pane stays usable.
- Pane state is declared in the window's state table as data (which view each pane shows, focus mode, narrow mode), not ad hoc booleans; per window; kept across reloads.
- Keyboard and the control interface (`docket ui send`, `ui state`) keep working: state reports both panes; existing navigation commands map sensibly (say how).
- Unreadable-repo messages and failure reasons from docket-dnc.34 show in each pane.
- Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml, crates/docket-platform/tests/boundary.rs.
- Product text says owner; theme colours only. Two sibling builds are changing the window at the same time: keep edits to shared view code small and expect a merge.
- Window tests find their click targets by what they are where the harness allows, not by fixed pixels that break on the next layout change.

## Skills
tdd for the pane state table and narrow-mode transitions; ux-critique on captures at wide, at the Hyprland half-screen width, and narrow; verify-before-claiming; code-review (Standards, Spec) against the base.

## Done when
Acceptance in the ticket; tests cover: both panes usable together, answering a question while each ticket view is open, Focus tickets and back, narrow toggle remembering each pane, repo change with an open decision, control interface state; `scripts/gate.sh` passes; scratch window on workspace 15 silent, closed and verified.

## Report back
What changed, the state table, tests, commit SHAs, gate tail, critique findings fixed or open, what you would change about the two coordinator defaults. Captures as PNG under builds/docket-dnc.37.3/evidence/ in the main checkout with made-up data: before (flat bar), split with Board, split with List, split with Graph, focus mode, narrow in each toggle position, repo changed with a decision open, an answered question's receipt. Then send the report path.

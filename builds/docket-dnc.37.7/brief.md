# Brief: docket-dnc.37.7 — Graph: mark all ready work go in one action

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-allgo on feat/docket-dnc.37.7-mark-all-go. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.37.7 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.7/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.37.7 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.7/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 98bb7a8b724b9c0bea0a200cbb9b013a65b1e43d (current main; you are already on the branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
On the Graph the owner marks every ready, unmarked ticket go in one action, per epic or for everything shown, sees what will be marked first, and can undo it as one action. Read `docket show docket-dnc.37.7`: his words and the acceptance list.

## Read first
AGENTS.md; the ticket; the go mark in docket-core (who may set it, how it is recorded, `docket go`, `ready --go`), the Graph view and its Mark go control, the drawer's Go control, the wake-up sender ("[docket] ready: ..." lines to coordinators) and its batching; spec docs/specs/docket.md on go marks (an epic's mark covers its children: check what the code does and keep the two consistent); ui-patterns and ux-critique skills.

## Decisions already made
- Only tickets that are ready (open, unblocked, not building, not already covered by a mark) are marked. Go ahead of time on blocked work is not part of this ticket: say in the report what it would take.
- Controls: a "Mark N go" action on each epic's heading in the Graph, and one for the whole view; each shows its count; zero ready means the control is absent or disabled with the reason.
- Preview: hovering or focusing the control highlights the nodes it would mark; clicking marks them at once (no dialog), then shows a receipt in place with "Undo" for a short time and until the next action; Undo clears exactly the marks that action set, and nothing set before it.
- One core operation sets many marks in one write per repo, all or nothing, each recorded as the owner's exactly like a single mark, through the same owner-only path the window already uses. No new CLI flag for agents; if a CLI form is natural (`docket go --all-ready [--epic ID] --owner`), add it with the same owner rule and tests.
- Coordinators get one wake-up line naming the tickets, not one per ticket.
- A failed write says why on the control (docket-dnc.34's pattern) and marks nothing.
- Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml, crates/docket-platform/tests/boundary.rs.
- Product text says owner; theme colours only. Two sibling builds are changing the window at the same time: keep edits to shared view code small and expect a merge.
- Window tests find their click targets by what they are where the harness allows, not by fixed pixels that break on the next layout change.

## Skills
tdd for the batch operation, undo and the wake-up batching; verify-before-claiming; code-review (Standards, Spec, Risk: it writes several ticket files) against the base.

## Done when
Acceptance in the ticket; tests cover: counts, only ready tickets marked, all-or-nothing on failure, undo exact, one wake-up, owner-only; `scripts/gate.sh` passes; scratch window on workspace 15 silent with a scratch runtime so no real coordinator is woken, closed and verified.

## Report back
What changed, tests, commit SHAs, gate tail. Captures as PNG under builds/docket-dnc.37.7/evidence/ in the main checkout with made-up data: graph before, hover preview, after with receipt, after undo, per-epic control, failure. Then send the report path.

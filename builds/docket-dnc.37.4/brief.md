# Brief: docket-dnc.37.4 — Split desk: Pull requests in the decision pane; each pane keeps its place

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-pane-pulls on feat/docket-dnc.37.4-pane-pulls. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.37.4 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.4/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.37.4 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.4/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 43c2a1b9e92e3e7ab2c5759a5cb776b5b85d49a6 (feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never drive or capture Ryan's own window; never read or write his real config or data folders. Scratch repos with separate XDG config, data and runtime folders at literal paths.
- One commit per shell command where lint configuration differs; plain add-then-commit lines are fine. Stage a merge resolution in its own command before committing.
- A safety hook refuses owner actions unless the target is plainly a scratch git repository outside the owner's config. No shell variables or command substitution in paths. For any PTY probe set SHELL=/bin/sh.
- The same hook refuses a shell script that writes a file when it cannot tell the destination. Write files with your file tool, or one literal destination per command.
- Never call GitHub for a real pull request from a test, and never write to one: use the existing forge fixtures.

## Goal
In the Split desk, Pull requests becomes a view of the decision pane beside Questions, and each pane keeps its scroll position and selection whatever the other pane does. The ticket (in this worktree; commit it first if it shows as changed) is the scope.

## Read first
AGENTS.md; the ticket; /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.3/brief.md and the reports beside it (how the Split desk was built and its pane state table); /home/rpmessner/dev/utils/docket/notes/2026-12-13-research-navigation-concepts.md section B; docs/specs/docket.md decisions on the Split desk and on pull requests (35 to 38 are the newest).

## What exists
- `crates/docket-window/src/desk.rs`, `navigation.rs`, `divider.rs`: the two panes and their state table. Pull requests is today a full-width view reached from the Decisions group.
- `crates/docket-window/src/pulls.rs` and `pulls/`: the Pull requests screen with Approve, its receipts, and since decision 38 "Send back for a fix" with its receipts.

## Decisions already made
- The decision pane has two views, Questions and Pull requests, switched from the Decisions group; the full-width Pull requests view goes away. Badge counts for both stay visible whichever is shown.
- The pull request card opens inside the decision pane, over the list, the same way question evidence does. The ticket pane stays usable.
- Rows must work at the decision pane's width (about 35% of the window, and the narrow single-pane mode): say how a row lays out at that width; no clipped button, no hidden status. Approve and Send back keep their exact behaviour, copy and receipts.
- Pane state stays in the state table as data: each pane's view, and per view its scroll position and selection. Switching the decision pane between Questions and Pull requests, changing the ticket view, Focus tickets and back, and the narrow toggle all restore each view where it was. Kept across reloads as the existing pane state is.
- Changing repo with a pull request card open follows the rule already used for an open question: it stays until dismissed, labelled with its repo.
- The control interface (`docket ui send`, `ui state`) reports the decision pane's view and keeps existing navigation commands working; say how the old Pull requests navigation maps.
- Three sibling builds are changing the window at the same time (a Stalled group on the Go tab and status line; an epic map on the Graph; coordinator states on the status line). Keep edits to shared view code small and expect a merge.
- Protected, do not change: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml, crates/docket-platform/tests/boundary.rs.
- Spec decision (use number 40; the coordinator renumbers at integration if needed) and README.

## Skills
principles (state-machine-skeleton); tdd for the pane state transitions; ui-patterns; ux-critique on captures; verify-before-claiming; code-review against the base: Standards, Spec.

## Done when
Every acceptance box holds with evidence; rendered tests with real clicks cover: switch decision view and back with scroll and selection kept on both, ticket view changes leaving the decision pane alone, Approve and Send back from the pane with their receipts, card open then repo change, narrow mode; captures with made-up data at 658 and 1198 logical pixels and at narrow, before and after; `scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path (later rounds report-r2.md and so on): the state table change, row layout at pane width, captures, tests, commit SHAs, gate tail, critique findings fixed or open, a Try it block. Then send the path.

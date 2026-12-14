# Brief: docket-dnc.37.5 — Project picker for 20 projects, and All projects decision queues

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-picker on feat/docket-dnc.37.5-project-picker. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.37.5 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.5/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.37.5 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.5/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 74c9b7de4f52a27d1a8f25822cfdbd03d098fe3b (feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never drive or capture Ryan's own window; never read or write his real config or data folders. Scratch repos with separate XDG config, data and runtime folders at literal paths.
- One commit per shell command where lint configuration differs; plain add-then-commit lines are fine. Stage a conflict resolution in its own command, then a plain `git commit` in the next.
- A safety hook refuses owner actions unless the target is plainly a scratch git repository outside the owner's config. No shell variables or command substitution in paths. For any PTY probe set SHELL=/bin/sh.
- The same hook refuses a shell script that writes a file when it cannot tell the destination. Write files with your file tool, or one literal destination per command.
- Never call GitHub for a real pull request from a test, and never write to one: use the existing forge fixtures.
- The ticket file in this worktree is already the right version. Do not copy ticket files from anywhere else.
- On a loaded machine run the gate as `RUST_TEST_THREADS=4 scripts/gate.sh`; an existing test fails with "Text file busy" otherwise.

## Goal
The row of repo buttons at the top right becomes a picker that still works with 20 projects, and an "All projects" scope shows every project's questions and pull requests in the decision pane. The ticket is the scope, with the corrections below.

## Read first, before designing
AGENTS.md; the ticket; README.md (the window sections); docs/specs/docket.md from the Split desk decisions to the end; `crates/docket-window/src/view.rs` (`repo_button` and the switcher it builds), `desk.rs`, `navigation.rs`, `questions.rs`, `pulls.rs`; /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.3/brief-r4.md and report-r4.md. The ticket was written before most of the current window existed: where the code already does something the ticket asks for, say so and build only what is missing.

## Decisions already made
- The owner's round 4 decision overrides the ticket's third acceptance box. There is no pin, no floating card and no Dismiss: changing project shows that project, an open reading of the previous one closes, and each project remembers its own decision tab, open card, scroll and typed draft and restores them on return. Keep exactly that. The box is met by restoration, and the report says so.
- Picker: one control where the repo buttons are. Closed, it shows the current scope's name and its badges. Open, it lists pinned projects first, then the rest by name, each with its nonzero counts in the existing order (Questions, Your steps, Pull requests, Go); typing filters by name; arrow keys and Enter choose; Escape closes; it fits 20 projects without overflowing the window at 658 and 1198 logical pixels. Pinned projects also stay one click away outside the open list (say how many fit at each width and what happens to the rest). Pinning is a window preference kept with the window's other saved state, never written into a repo or the owner's config.
- With five or fewer projects the window must not get worse: say what it shows (recommendation: the buttons stay as they are and the picker appears above that number; choose one rule and state it).
- All projects scope: the first entry in the picker. The decision pane lists Questions and Pull requests from every project, each row naming its project, in one order (say which: oldest waiting first is the recommendation). Answering, Approve and Send back work from there and act on the row's own project, with the same receipts. Your steps, Go and Answered: say for each whether it combines or stays per project, and keep one rule.
- Ticket pane under All projects: per-project only. It keeps showing the last chosen project and says so in the pane header with the project's name; the picker changes it. Record this in the spec as the decision.
- Scope is declared in the window's state table as data (one project, or all with a ticket-pane project), not as a nullable selection. No state in which a row's action can reach a different project than the row names: make that unrepresentable and test it with two projects whose pull requests share a number.
- The control interface (`docket ui send`, `ui state`) reports the scope and can set it; existing repo-selection commands keep working.
- Sibling builds are changing the window now: a global coordinator control is being added near the top bar, the Graph gets an epic map, and the Go tab and status line have a new Stalled group and count (already merged in some branches, not in your base). Keep the top bar change contained in its own module and expect a merge.
- Protected, do not change: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml, crates/docket-platform/tests/boundary.rs.
- Theme colours only; product text says owner. Spec decision (use number 44; the coordinator renumbers at integration) and README.

## Skills
principles (state-machine-skeleton; illegal states unrepresentable); tdd for the scope state and row-to-project binding; ux-laws (Hick, Fitts) and ui-patterns for the picker; ux-critique on captures; verify-before-claiming; code-review against the base: Standards, Spec, Risk (owner actions reaching the right project).

## Done when
Every acceptance box holds with evidence (the third as corrected above); rendered tests with real clicks and keys cover: 20 projects, search, pin and unpin, keyboard choice, All projects answering and approving the right project, switching scope and back with each project's state restored, five-or-fewer projects, narrow mode; captures with made-up data at 658 and 1198, before and after, picker closed and open; `RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path (later rounds report-r2.md and so on): the state table, the rules you chose where this brief says "say", captures, tests, commit SHAs, gate tail, critique findings fixed or open, a Try it block. Then send the path.

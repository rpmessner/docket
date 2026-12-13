# Brief: docket-dnc.37.15 — Back and forward through where you have been

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-history on feat/docket-dnc.37.15-history. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.37.15 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.15/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.37.15 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.15/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: fe937dd5061a5f47bdc7c907147437e74f3622e7 (the split desk branch feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
The owner can press the mouse back and forward side buttons (and Alt+Left, Alt+Right) to move through the places he has been in the window, as in a browser. His words: "a browser history style stack going and let the mouse forward/backward buttons let you navigate that stack". Read `docket show docket-dnc.37.15` (ticket file is in this worktree, uncommitted: commit it first): its acceptance list is the scope.

## Read first
AGENTS.md; the layout machine crates/docket-window/src/desk.rs, navigation.rs, the per-repo view state (Shell.views), the reading pane and how Close returns to where it came from; how the event log records navigation (kind navigation: state, event, next, target); gpui's mouse API for the side buttons (find the real names in the vendored or locked gpui source, do not guess: look for a navigate button and direction) and whether Wayland delivers them; print or trace to confirm on this machine in a scratch window.

## Decisions already made
- One history for the window, across repos. An entry is a snapshot of place: repo, ticket view, Decisions tab, layout focus state, open ticket or document, selected epic, selected question or pull request, and the scroll offsets of the panes shown. Derive it from the existing navigation state rather than adding parallel fields; restoring an entry goes through the existing machines' events (or one explicit Restore event they declare), never by writing fields behind their backs.
- Declare the history itself as a small table (for example AtTip, Back; events Visit, GoBack, GoForward) with a pure step returning effects; Visit while not at the tip truncates forward entries. Consecutive identical places collapse. Bound it (say 200).
- What records a Visit: repo switch, ticket view change, Decisions tab change, opening or closing a ticket or document, selecting an epic, selecting a question or pull request, focus changes of the layout. Not: scroll, typing, divider drag, hover, reloads, receipts.
- History never performs or reverses a write. Drafts in answer fields are kept as they are today when leaving and returning.
- A place whose target is gone is skipped in that direction; if nothing valid remains, nothing happens.
- Existing Close and Escape behaviour is unchanged; Close creates a new entry (it is a navigation), it does not pop.
- Keys: mouse back and forward buttons, Alt+Left, Alt+Right. Do not steal these while a text field has focus if the field uses them (Alt+Left is word-left in some fields: check what the editor does and prefer the field).
- No new visible controls. Wire state reports history length and position so tests and the coordinator can read it.
- A parallel build (docket-dnc.37.14, Backlog) is adding a fifth ticket tab on the same base: write the place type so a new tab is one more enum value; expect a merge later.
- No lint or protected file changes. Scratch windows only on workspace 15 silent with isolated XDG dirs, closed and verified; never drive the owner's window.

## Skills
principles (state-machine-skeleton); tdd with rendered tests using named hits and synthesized side-button events; verify-before-claiming; code-review against the base: Standards, Spec, Risk (state restored through the machines).

## Done when
Acceptance holds; tests cover back and forward across repo switch, tab change, ticket open and close, selection, truncation after going back, scroll restored, missing target skipped, text field focus, and that no write happens; the side buttons are confirmed to arrive on this machine (say how); `scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, the tables, a Try it block, what was not verified, commit SHAs, gate tail. Then send the path.

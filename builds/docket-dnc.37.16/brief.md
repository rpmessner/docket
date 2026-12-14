# Brief: docket-dnc.37.16 — Select and copy text anywhere it is shown

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-select on feat/docket-dnc.37.16-select-text. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.37.16 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.16/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.37.16 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.16/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: ba3764c57e4db6c0acf7042846f60e53bf49db14 (the split desk branch feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.
- One commit per shell command: a hook refuses a line holding more than one commit in this repo.

## Goal
The owner can select text with the mouse and copy it from anything that is not a button: cards, rows, the reading pane, documents, questions. His words: "be able to select & copy text from non-buttons, things like cards & document views". Read `docket show docket-dnc.37.16` (ticket file is in this worktree, uncommitted: commit it first): its acceptance list is the scope.

## Read first
AGENTS.md; how text is drawn today (view.rs, the reading pane and document view, markdown rendering, the answer editor which already has selection); what the locked gpui version offers for selectable static text (look in the vendored or cargo registry source for the real API: styled or interactive text, text layout hit-testing by position, clipboard and primary selection write; do not guess: print or trace to confirm); crates/docket-platform for where clipboard access belongs (the boundary test forbids platform names elsewhere).

## Decisions already made
- Start with the reading pane and document view (long text, the main need), then questions and pull request text, then rows and cards. Land in that order as separate commits; if rows and cards cannot be done without breaking click-to-open, stop after the first two, say why, and propose the cheapest alternative (for example copy-on-key for the focused row).
- One shared selectable-text element used everywhere, not per-view code. Selection is per pane; a drag that leaves the pane keeps selecting within it. Dragging past the top or bottom edge scrolls.
- A click without movement beyond a small threshold is a click, exactly as today. A drag starting on a card or row selects and does not open it.
- Ctrl+C copies; releasing the mouse also sets the primary selection (Wayland) so middle-click paste works. Copied text is the plain text as shown, paragraphs separated by newlines, no markup.
- Double-click selects a word, triple-click a paragraph. Shift+click extends. Escape or a click elsewhere clears.
- Selection state is a small declared table (Idle, Pressed, Dragging, Selected) with a pure step; it never creates a history entry, never triggers a write, and clears on navigation.
- Keyboard selection of static text is out of scope. Buttons, tabs and counts are not selectable.
- The mouse back and forward buttons and the divider drag keep working; check both against the new drag handling.
- No lint or protected file changes. Scratch windows only on workspace 15 silent with isolated XDG dirs, launched under the silent rule from the start; never drive the owner's window. Ask the coordinator before any other visible change.

## Skills
principles (state-machine-skeleton); tdd with rendered pointer tests (press, move, release at named text positions) asserting the selected string and the clipboard through a test double; verify-before-claiming; code-review against the base: Standards, Spec, Risk (click behaviour unchanged).

## Done when
Acceptance holds for the slices landed; tests cover drag within a paragraph, across paragraphs, word and paragraph clicks, click-without-drag still opening a card, drag on a card selecting without opening, copy, clear on navigation, divider drag and history buttons unaffected; captures sel-*.png at 1198 of a selection in the reading pane and on a card; a real copy and paste verified once in a scratch window (say how); `scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what landed per slice, the table, Try it, what was not verified, commit SHAs, gate tail. Then send the path.

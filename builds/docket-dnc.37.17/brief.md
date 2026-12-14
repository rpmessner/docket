# Brief: docket-dnc.37.17 — Answered questions: design pass (variants only, this round)

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-answered2 on feat/docket-dnc.37.17-answered-history. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.37.17 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.17/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.37.17 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.17/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: ba3764c57e4db6c0acf7042846f60e53bf49db14 (the split desk branch feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.
- One commit per shell command: a hook refuses a line holding more than one commit in this repo.

## Goal
This round ends in a choice for the owner, not a finished feature: two or three real, rendered variants of how answered questions are shown, so he can pick. His words: "the answered list is starting to get long and unwieldy, maybe a better way to scan through old questions with a design pass". Read `docket show docket-dnc.37.17` (ticket file is in this worktree, uncommitted: commit it first). Round 2 will build the variant he picks.

## Facts
The owner's four repos hold 29, 30, 36 and 57 answered questions after two days; most are 'Merge PR?' approvals written by the Approve button, the rest are choices, confirms and written answers. Today answered questions sit in the Questions tab below the open ones as full cards.

## Read first
AGENTS.md; the Questions tab code and its card; the Pull requests tab (how merged or approved items are shown); the Backlog and Go tabs for the row style already in use; the ui-patterns and ux-critique skills.

## What to produce
- A fixture with at least sixty answered questions of realistic mix and age (spread over weeks), plus three open ones. Fixture content only: nothing from the owner's repos.
- Two or three genuinely different variants, each rendered at 658 and 1198 in the real window code behind a temporary switch (an environment variable is fine; it does not ship). Suggestions, not a required set: (a) open questions as cards, answered collapsed to one-line rows grouped by day with a text filter and a 'hide merge approvals' toggle; (b) a separate Answered tab in Decisions, plain count in parentheses as Backlog has, rows with kind chips and filters, the Questions tab showing only open ones; (c) answered questions leave the list entirely and are reached from their ticket and from a search field. Use your judgement; at least one variant must remove merge approvals from the default view, since the Pull requests tab already records them.
- For each: one-line row content (when, title, answer in a few words, ticket), what opening a row shows, where Reopen lives, the empty and no-match copy, and how it behaves with 500 rows (do not lay out every row).
- Run the ux-critique lenses on each rendered variant and fix what the variant can fix. No floating cards, no badges that imply urgency on history, counts in parentheses.
- Captures ans-<variant>-658.png and ans-<variant>-1198.png, and a short comparison: what each is best at, what it costs, your recommendation.
- Draft the docket question for the owner (kind choice, one option per variant, your recommendation) in the report. Do not file it.

## Boundaries
Commit the fixture and the variant code on this branch so round 2 can keep one and delete the others. No lint or protected file changes. Scratch windows only on workspace 15 silent with isolated XDG dirs, launched under the silent rule from the start; never drive the owner's window.

## Skills
prototype (UI branch) adapted to this app; ui-patterns; ux-critique; verify-before-claiming.

## Done when
The captures exist and have been looked at by you; `scripts/gate.sh` exits 0 with the switch off.

## Report back
At the standing-rules report path: the variants with capture paths, critique findings fixed and open, the comparison, the drafted question, commit SHAs, gate tail. Then send the path.

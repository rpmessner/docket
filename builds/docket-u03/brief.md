# Brief: docket-u03 — docket question new refuses a question that asks to merge or approve a pull request

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-noprq on fix/docket-u03-no-pull-request-questions. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-u03 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-u03/report.md, not inside this worktree. Then run `hc send t1 "[docket-u03 report] /home/rpmessner/dev/utils/docket/builds/docket-u03/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 2837f7ccccde59d6fc7167df1fef518c5ecd0f16 (origin/main; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.
- One commit per shell command where lint configuration differs; plain add-then-commit lines are fine.
- A safety hook refuses owner actions unless the target is plainly a scratch git repository outside the owner's config. For probes: create the scratch repo at a literal absolute path in its own command, then `cd /literal/path && ...`, no shell variables or command substitution in paths, XDG_CONFIG_HOME set to a literal isolated folder, and a recording hc stand-in first on PATH. Never read the owner's real config or reach the real hc. Fixture generators go under a crate's fixtures or tests folder, never scripts/.

## Goal
Nobody can file a docket question whose purpose is to get a pull request merged or approved. The owner, 2026-12-13: 'there's a whole separate tab for pull requests, you shouldn't be asking questions for pull requests'. Read `docket show docket-u03` (ticket file is in this worktree, uncommitted: commit it first).

## Read first
AGENTS.md; the question new command and its help; docket --skill text on merges; how the window's Approve button records its approval (it must keep working: it is the only writer of pull approvals).

## Decisions already made
- Refuse when BOTH hold: a GitHub pull request URL appears in the title, ask or an evidence item (any repo, configured or not), AND the title or ask asks to merge, approve, land or ship it. Keep the wording test a small declared list in one place, case-insensitive, whole words.
- `--pull` on the command line is refused outright for agents with the same message (the help already forbids it); the window's own approval path is separate and unaffected. If the command line path is what the window calls, keep an explicit internal route for the window and say how it is distinguished.
- Message, on stderr, exit 2: pull requests are approved on the Pull requests tab; for a repo that is not on the tab, name the pull request to the owner in chat or ask for the repo to be added; do not file a question.
- Must pass: a choice question about how to publish a fix that cites a pull request as evidence; a question that mentions merging branches with no pull request URL; any question without a URL.
- Tests at the command line seam for the planted case in the ticket, the must-pass cases, and the window approval path. Update help, docket --skill and README.
- No lint or protected file changes.

## Skills
tdd; ui-patterns for the message; verify-before-claiming; code-review against the base: Standards, Spec, Risk (do not break the Approve button).

## Done when
Acceptance holds; `scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, the rule, tests, commit SHAs, gate tail. Then send the path.

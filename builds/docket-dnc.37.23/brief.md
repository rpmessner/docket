# Brief: docket-dnc.37.23 — Send a failing or conflicting pull request back for a fix

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-sendback on feat/docket-dnc.37.23-send-back. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.37.23 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.23/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.37.23 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.23/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 8fcde31073a9a8a34600138bb8ce53d52f60c00c (feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never drive or capture Ryan's own window; never read or write his real config or data folders. Scratch repos with separate XDG config, data and runtime folders at literal paths.
- One commit per shell command where lint configuration differs; plain add-then-commit lines are fine. Stage a merge resolution in its own command before committing.
- A safety hook refuses owner actions unless the target is plainly a scratch git repository outside the owner's config. No shell variables or command substitution in paths. For any PTY probe set SHELL=/bin/sh.
- The same hook refuses a shell script that writes a file when it cannot tell the destination. Write files with your file tool, or one literal destination per command.
- Never call GitHub for a real pull request from a test, and never write to one at all: use the existing forge fixtures.

## Goal
On the Pull requests tab, a pull request that fails a check or conflicts gives the owner one button that hands it back to the repo's coordinator for a fix. The ticket (in this worktree, uncommitted: commit it first) quotes him and is the scope.

## What exists
- `crates/docket-window/src/pulls/forge/row.rs`: `Pull::status()` returns Conflicts / Failing / Pending / Draft / Mergeable from `mergeable` and `statusCheckRollup`; only Mergeable rows get Approve.
- Approve: `pulls.rs` `approve`, the store's `approve_pull`, `docket_wire::Detail::Approved`, receipts in `pulls/view.rs` (Telling, Sent, Failed, Local). Reuse this path's shape; do not fork a second delivery mechanism.
- Approvals are docket question records ("Merge PR?") read by a merge guard in another repo: a send-back must never look like one.

## Decisions already made
- The record: a send-back is its own record kind beside approvals, keyed by pull request URL and head commit, holding reason, check names, when, and delivery result. Pick the storage that matches how approvals are stored (tracked or local) and say why; it must not create a "Merge PR?" question or an answer of accept. Command line: `docket pull sent-back [--json]` to list and show; name it to fit the existing catalog if a better verb exists.
- The forge query must fetch what the message needs: head commit (`headRefOid`), base branch, and failing check names (name, conclusion, link). Extend the field list; keep the fixtures in step.
- Message to the coordinator, one line, same notice style as the others: `[docket] <repo> #<n> sent back: <checks failed: A, B | conflicts with <base>> at <short sha>. Run: docket pull sent-back <n>` (adjust to the real command).
- Row states as one table (principles: state-machine-skeleton), derived in one function: Mergeable, Pending, Draft, Failing, Conflicts, SentBack { at head }, Approved. SentBack applies only while the head is unchanged and the row still fails or conflicts; a moved head returns the button; a now-mergeable row is a normal Approve row. Failing and Conflicts together: Conflicts wins the label, the message names both.
- Button copy: "Send back for a fix". After: "Sent back · <when> · sent to <name>" using the same receipt wording family as Approve, including not delivered and no coordinator. A failed delivery keeps the record and offers "Send again".
- An already approved pull request that later fails or conflicts: the approval stays on record; the row shows the failure and the Send back button (an approved-but-unmergeable pull request is exactly when the owner needs it). Say how the row reads.
- Never comments on GitHub, never changes the pull request.
- Rendered tests with real clicks and a recording coordinator: failing, conflicting, both, head moved, became mergeable, delivery failed, no coordinator, approved-then-failing. Captures at 658 and 1198 of a failing row before and after; ux-critique: one main action per row.
- Another change just merged in your base touched the Go tab and coordinator status line; stay out of both.
- No lint or protected file changes. Spec decision (next free number: 38) and README.

## Skills
principles (state-machine-skeleton); tdd; ui-patterns; ux-critique; verify-before-claiming; code-review against the base: Standards, Spec, Risk (owner records; anything a merge guard reads).

## Done when
Every acceptance box holds with evidence; `scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path (later rounds report-r2.md and so on): the table, the record and where it lives, the command, the message text, captures, tests, commit SHAs, gate tail, a Try it block. Then send the path.

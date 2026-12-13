# Brief: docket-dnc.30.2 — Pull requests view: what is waiting on Ryan, with assent

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-prs on feat/docket-dnc.30.2-pull-requests. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.30.2 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.30.2/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.30.2 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.30.2/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 471920442e820dd468407836753e06791882970c (branch chore/feed-epic: main plus this epic's ticket files). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
Ryan: "some kind of PR tab that lets you at least assent to PR merges or ... 'hey we're waiting on you to merge and approve these PRs' — we don't have to be the source of truth on these, GitHub is much better for that, but we should have some kind of way to let me know what's holding things up". A Pull requests screen in the window: open pull requests per configured repo, read from GitHub, with an Approve action that records his assent in the form the merge hook already checks and tells the coordinator.

## Read first
AGENTS.md; `docket show docket-dnc.30` and `docket show docket-dnc.30.2`; docs/specs/docket.md (decision 22b and its notice exception; questions: confirm kind, evidence, `Question::approves`; the navigation skeleton) and docket.design.md; crates/docket-core herdr.rs (how an external program is called with a deadline) and question.rs/delivery; docket-window: how Timeline was added as a screen (builds/docket-dnc.24/report-r3.md) and how badges count (builds/docket-dnc.29/report.md); ~/dev/dotfiles/agents/claude-hooks/merge-approval.py (read only: exactly what an approval must look like for `gh pr merge <url>` to pass).

## Decisions already made (coordinator's; record any you change and why)
- Source: `gh pr list --json ...` per configured repo, run in the repo's checkout with a deadline, off the UI thread, refreshed on entering the screen, on a manual Refresh control and at most every few minutes while the screen is open. No token handling, no HTTP client, nothing stored except Ryan's assent. gh missing, not logged in, offline or a repo without a GitHub remote: the screen says which, per repo, and everything else keeps working. Probe gh's real JSON fields and exit codes before designing around them. In tests gh is a stub on PATH.
- Shown per pull request: number, title, branch, age, draft or not, whether it can merge (mergeable, conflicts, failing or pending checks: one plain word plus colour from Theme), and whether Ryan has already approved it here. Oldest first; conflicted ones flagged. Clicking the title opens it in the browser (the existing guarded URL open). Private repo titles stay on Ryan's screen only: no pull request data in logs beyond repo and number, none in anything committed.
- Approve: records a confirm question in that repo, already accepted by Ryan, with the pull request URL as evidence, so `Question::approves` and the merge hook accept it. The question needs a ticket: take the ticket id from the branch name or title when it parses as one of the repo's tickets, otherwise ask Ryan to pick from that repo's open epics in a small chooser; never invent an id. If an open confirm question for that URL already exists, Approve answers that one instead of creating a second.
- After Approve, notify the coordinator terminal with the existing notice path (fixed form for resting agents). Which terminal: a `coordinator = "<address>"` key in docket's config, optional; absent means no notice and the row says "approved; no coordinator to tell". docket itself never merges.
- A badge on the Pull requests button and per repo button for pull requests not yet approved, sharing the badge code; decide how it sits beside the question badge on repo buttons and show both in a capture.
- New screen in the navigation table; `docket ui send pulls`, `ui state` reports rows (repo and number only) and counts; interaction log records navigation and approvals.
- Record in docs/specs/docket.md as a new decision marked (user, 2026-12-13): docket may read GitHub through gh, read only, GitHub stays the source of truth.
- No new dependency without asking. Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml. Another build is working on the sibling ticket at the same time and both add to the navigation table, bars, catalog/help and skill.txt: keep shared-file edits minimal and additive.

## Skills
tdd at the parsing and row-state functions with recorded gh JSON, and through GPUI dispatch for Approve with a stub gh; verify-before-claiming; code-review (Standards, Spec, Risk for the approval record and for running an external program) against the base.

## Done when
Tests cover gh missing, not logged in, timeout, malformed JSON, conflicts, an existing open question, a branch without a ticket id; an approval made in a scratch repo passes the real merge-approval.py when fed the matching command as text (do not run any gh pr merge); `scripts/gate.sh` passes; captures in builds/docket-dnc.30.2/evidence/ from a scratch window with stub data.

## Report back
What changed, gh fields used, the approval record's exact shape and the hook check result, evidence, review findings, commit SHAs, gate tail, a `## Try it` block. Then send the report path.

# Brief: docket-dnc.30.9 — Approve finds the ticket; one new-ticket fallback

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-choice on fix/docket-dnc.30.9-ticket-choice. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.30.9 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.30.9/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.30.9 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.30.9/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 0c97dcb186e2b71bd5fe3f6e6ddcb44ee9fe2e40 (local branch chore/docket-dnc.30-tickets: origin/main plus ticket files). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
Approving a pull request never asks Ryan to pick an epic that does not fit. Read `docket show docket-dnc.30.9` for what happened and the acceptance list.

## Read first
AGENTS.md; `docket show docket-dnc.30.9`; builds/docket-dnc.30.5/report.md (the inline prompt you are changing) and builds/docket-dnc.30.2/report.md; spec decision 22c; the pulls code and tests.

## Decisions already made
- Inference order: branch name, title, description, ticket files the pull request adds or changes. Extend the background `gh` read (body, files) keeping one call per repo if gh allows it, never on the UI thread, no new dependency. Only this repo's open tickets count.
- One candidate: Approve is one click; the row shows "→ <id>" so he sees where it goes. Several: the in-place prompt lists only those. None: the prompt offers "New ticket for this pull request" and Cancel. Remove the epic list.
- New ticket: docket-core's normal locked write path, type task, title from the pull request, body with its URL; then record the approval on it. Both off the UI thread; if the second write fails the row says exactly what exists.
- Never guess between several; never use a closed ticket silently (say the match is closed and offer the fallback).
- Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml.

## Skills
tdd with the stub gh; verify-before-claiming; code-review (Standards, Spec) against the base.

## Done when
Tests cover each inference source, ambiguity, closed-only match, the new-ticket path and its failure; `scripts/gate.sh` passes; scratch windows on workspace 15 silent, closed and verified.

## Report back
What changed, tests, commit SHAs, gate tail. Then send the report path.
Captures as PNG under builds/docket-dnc.30.9/evidence/ in the main checkout: before/after pairs cropped to the row and prompt, one full window, stub data only, a caption each.

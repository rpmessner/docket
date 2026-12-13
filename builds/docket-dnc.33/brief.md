# Brief: docket-dnc.33 — A merge approval concerns the pull request itself

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-pullq on feat/docket-dnc.33-pull-approval. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.33 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.33/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.33 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.33/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: df6f8fe5da21bc4e4e5cfe8670960e0fe1878c05 (local branch chore/docket-dnc.30-tickets-2: current main plus ticket edits). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
Approving a pull request never needs a ticket to hang the approval on, so no prompt, no placeholder ticket, no duplicate after merge. Read `docket show docket-dnc.33` including its note: the decision is made. A sibling build (docket-dnc.32) is renaming the owner's first name to the role "owner" across flags, types, help and docs at the same time: write new text with "owner" from the start, never the name, and expect to merge main before close-out; do not do its rename for it.

## Read first
AGENTS.md; `docket show docket-dnc.33`; docs/specs/docket.md on questions (decisions 20 to 22c) and docket.design.md; the question model, store, state machine and `check` in docket-core; `question new/ls/show` in the CLI and their JSON; the pulls approve path in the window (builds/docket-dnc.30.2, .30.5, .30.9 reports); the Questions screen card; `~/.claude/hooks/merge-approval.py` (read only: it finds an accepted confirm question whose evidence contains the pull request URL, by running `docket question ls --json` in the repo).

## Decisions already made
- A question concerns either a ticket or a pull request: exactly one. Stored as an optional `pull` field holding the canonical pull request URL, with `ticket` absent; existing question files (ticket present, no pull) stay valid byte for byte. JSON output keeps `ticket` (null for these) and adds `pull`. The id prefix stays the repo's.
- CLI: `docket question new --pull <url> --kind confirm ...` as the alternative to `--ticket`; a pull question is confirm-kind only; the URL must be a github.com pull request URL of a repo; evidence gets the URL automatically so the hook keeps working unchanged. Prove that with a test that runs the real hook script as text against a scratch repo holding such a question (allowed for that URL, blocked for another), the way the coordinator checked it earlier: text in, exit code out, no merge.
- Window Approve: one click always. It writes an accepted pull question (same duplicate guard, keyed by URL: an existing open or accepted one is reused, never doubled). Remove the ticket prompt, the candidate list and the new-ticket fallback and their state. Keep ticket inference only as a read-only "→ <id>" hint on the row and card when one is found; it no longer gates anything.
- Questions screen: a pull question's card shows the pull request (repo #n, title if known) where the ticket would be, and opens the pull request card or its URL.
- `check`: a pull question needs no ticket; everything else as before. Notices and wake-ups unchanged.
- Explicit state table changes only where the removed prompt lived; delete what is dead, no vestiges.
- Spec and design text updated; `docket --skill` tells coordinators to ask merge approval with `--pull`.
- Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml, crates/docket-platform/tests/boundary.rs.

## Skills
tdd at the core and CLI seams first, then the window; verify-before-claiming; code-review (Standards, Spec, Risk: stored format and the merge rule) against the base.

## Done when
Acceptance in the ticket; old question files round-trip unchanged (test over this repo's questions/); the hook text test passes; a pull request adding its own new top-level ticket is approved in one click and leaves no ticket behind; `scripts/gate.sh` passes; scratch window on workspace 15 silent, closed and verified.

## Report back
Format before and after, what was removed, tests, commit SHAs, gate tail. Captures as PNG under builds/docket-dnc.33/evidence/ in the main checkout (row and card before/after, the Questions card for a pull question, full window), stub data only. Then send the report path.

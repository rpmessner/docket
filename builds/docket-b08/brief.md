# Brief: docket-b08 — Every Go mark shows what happened to it

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-pickup on feat/docket-b08-go-pickup-state. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-b08 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-b08/report.md, not inside this worktree. Then run `hc send t1 "[docket-b08 report] /home/rpmessner/dev/utils/docket/builds/docket-b08/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 4add94ef3bad8c989f79da128aeeeb8cd10f4022 (the split desk branch feat/docket-dnc.37.3-split-desk: Go tab, Backlog, coordinator routing, wake retry receipts; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
After the owner marks Go, he can see for every approved ticket whether it is building, held for a stated reason, waiting on something only he can do, or has not been picked up by anyone, and he is told when approved work sits unclaimed. His words: "I'm more interested in the gaps in skills/harness that allows things to be marked go but nothing picks them up ... if it's a gap in docket that's cool too, let's fix it there". Read `docket show docket-b08` (ticket file is in this worktree, uncommitted: commit it first).

## The gap, concretely
A Go mark becomes one message to a live coordinator session. Docket records only whether the send succeeded. It does not know whether the coordinator started a build, decided to wait, or never acted. Approved tickets that wait for a good reason (an owner step, another repo's ticket, a re-scope) therefore look identical to approved tickets nobody has. On 2026-12-13 eight approved tickets were ready across three repos with nothing building: none was lost, but the window could not say so.

## Read first
AGENTS.md; docs/specs/docket.md (decisions 22b, 22c, 33 with the three-kinds rule, 34; `ready --go`, capacity, stale claims, wake receipts); wake.rs and the receipt table from docket-b1n; the Go tab (go.rs, its panel) and Backlog; how live builds are read from Herdr labels; the dispatch skill's state table at ~/dev/utils/skills/skills/dispatch/SKILL.md (read only) for what a coordinator does on a wake-up.

## Decisions already made
- Derive, do not duplicate: an approved ticket's pickup state is computed from what exists (live build with its label = Building; open question linked to the ticket asked of the owner, or an open pull request for its branch = Waiting on you; hold = Held; otherwise Unclaimed), plus one new stored thing: the hold.
- A hold is live steering, so it lives in the git folder beside Go marks (decision 33): `docket/hold/<ticket-id>` with reason, what it waits on (owner step in words, a ticket id in any configured repo, or re-scope), who set it (the session address) and when. Commands: `docket hold <id> --reason <text> [--waits-on owner|<ticket-id>]`, `docket release <id>`, `docket hold --list --json`. No owner flag: a hold is the coordinator's statement, never an approval, and it never removes a Go mark. A hold on a ticket that is no longer approved and ready, or whose awaited ticket has closed, expires by itself and the ticket becomes Unclaimed again (and is announced once). check follows the docket-dnc.41 rule for entries naming absent tickets.
- Waits-on owner holds are the owner's to act on: show them in the Go tab under a heading 'Approved, waiting on you' with the reason as the instruction, and count them in the Go count. Other approved tickets appear under 'Approved' with a state word and, for held ones, the reason. The unmarked list stays first and unchanged. One heading line each; no cards, no floating elements.
- Unclaimed: approved, ready, no build, no hold, no open question or pull request, for longer than a threshold (default 10 minutes, configurable in config.toml). Flag it with the existing warning mark on the repo button and a line in the Go tab row saying which coordinator was told and when (from the wake receipt), or that nobody was reachable. Clears when the state changes.
- Do not re-announce: a ticket with an open linked question or pull request, or a hold, is not sent again as ready on reload or catch-up. It is sent once more when that condition ends.
- `ready --go --json` gains the pickup state per ticket; add `docket ready --go --unclaimed`. Wire state reports the same.
- Declare the pickup classification as a table with a pure function; cover its precedence (Building over Held over Waiting on you over Unclaimed) in tests.
- Spec and README updated (a new decision under 33). Words: 'held', 'waiting on you', 'unclaimed', 'building'.
- Ask the coordinator before any other visible change. No lint or protected file changes. Scratch windows only on workspace 15 silent with isolated XDG dirs, launched under the silent rule from the start, closed and verified; never drive the owner's window.

## Skills
principles (state-machine-skeleton); tdd at the core seam and with rendered tests by named hits; ui-patterns for the words; verify-before-claiming; code-review against the base: Standards, Spec, Risk (store in the shared git folder; no duplicate or lost announcements).

## Done when
Ticket acceptance holds except the skills-side line; tests cover each state, precedence, hold expiry by awaited ticket closing, threshold flag and clear, no re-announcement while held or in question, one announcement after release; captures pk-*.png at 658 and 1198 of the Go tab with all four states; `scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, the table, Try it, what the skills side must do on each wake-up line (hold or build in the same turn) so the coordinator can file it, what was not verified, commit SHAs, gate tail. Then send the path.

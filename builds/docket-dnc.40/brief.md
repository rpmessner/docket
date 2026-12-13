# Brief: docket-dnc.40 — Notices reach a repo's live coordinator

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-route on fix/docket-dnc.40-coordinator-routing. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.40 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.40/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.40 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.40/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: a00a7f01bb933526e739dd85f9eaf541d607430d (current main plus this ticket; you are already on the branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
The owner's Go marks and answers reach whoever is coordinating a repo now, and when nobody is, the window says so. Read `docket show docket-dnc.40`.

## Read first
AGENTS.md; the ticket; crates/docket-window/src/wake.rs and crates/docket-core/src/question/delivery.rs (how an address is chosen and guarded today, including the done/error branch and its comment); how live terminals are read (docket-core herdr module: one bounded snapshot per reload, from docket-dnc.39); the config reader for `coordinator` and `[coordinators]`; the spec decisions on wake-ups, notices and "Herdr runs, docket records" (docket reads Herdr labels, stores no live state, works without Herdr); `hc --skill` for labels and `hc get` fields.

## Reproduce first
With the Herdr stub: a repo whose configured coordinator address is a finished terminal and a different live terminal in that folder. Set Go on a ready ticket. Show today's outcome (no delivery, nothing shown). Keep as the failing test.

## Decisions already made
- Resolution order per repo: (1) exactly one live terminal with label role=coordinator whose cwd is the repo's main checkout (compare resolved paths; a linked worktree is not the main checkout); (2) the address in `[coordinators]` for that repo if live; (3) the global `coordinator` if live; else unreachable. Two or more matches at step 1 is "ambiguous": deliver to none, report both addresses.
- docket stores no address it discovered. Config stays as an explicit override; README says it is optional now.
- Catch-up: the window remembers, in memory per repo, which ready go-marked ids it has delivered and to which address. When the resolved coordinator changes to a new reachable address, it sends one wake-up listing the ready go-marked ids (one line, the existing format and size limits). Answers that were never delivered follow their existing retry rule to the new address. No repeated sends on every poll.
- Visibility: an unreachable or ambiguous coordinator for a repo with something to deliver shows a warning mark on that repo's button and a plain sentence on the Builds line when that repo is selected ("No coordinator is running for <repo>: 5 Go marks are waiting", "Two coordinators are running for <repo>"). Not a floating element; it takes layout space. `docket check` warns; `ui state` and a new `docket coordinator --json` (resolution per configured repo: address, how it was found, or why not) report it.
- The guard that refuses to type into a terminal whose foreground program is not the agent stays. A terminal in state done or idle with the agent in the foreground is reachable.
- A sibling branch (pull request 67) reworks panes and the repo buttons: keep view changes small and expect a merge.
- Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml, crates/docket-platform/tests/boundary.rs. Never run hc with XDG_RUNTIME_DIR changed; never send to a real terminal from tests or a scratch window.

## Skills
diagnosing-bugs; tdd (stub seam: finished configured address plus live labelled terminal; none; two; catch-up once; without Herdr); ui-patterns for the two sentences; verify-before-claiming; code-review (Standards, Spec, Risk: typing into the wrong terminal) against the base.

## Done when
The reproduction passes; acceptance in the ticket; `scripts/gate.sh` passes; scratch window on workspace 15 silent with scratch runtime and stub Herdr showing the warning, closed and verified.

## Report back
Cause, the resolution table, tests, the README section text, commit SHAs, gate tail, captures under /home/rpmessner/dev/utils/docket/builds/docket-dnc.40/evidence/. Then send the report path.

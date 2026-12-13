# Brief: docket-dnc.39 — A go mark on a stale in_progress ticket reaches nobody

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-stale on fix/docket-dnc.39-stale-claim-go. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.39 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.39/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.39 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.39/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 7b0fcfd086b6cc20c2916c02b185e4f5fba86956 (main plus the open batch-log fix and this ticket; you are already on the branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
An owner's Go on a ticket with an old in_progress status and no live build is acted on: it shows in the go queue and wakes the coordinator. Read `docket show docket-dnc.39`.

## Read first
AGENTS.md; the ticket; spec decision 12 (building means a live Herdr terminal labelled ticket=<id>; status in_progress is the fallback when Herdr is not running) and wherever readiness is defined; docket-core's readiness and `ready`/`ready --go`/`capacity`; how the CLI and the window each learn what is live from Herdr (`hc ls --label`), their failure paths; the wake-up sender's trigger; the Board's Building column and the Graph's node states; the skills stopgap ~/dev/utils/skills/skills/dispatch/scripts/go-state.py, read only, for the cases it handles.

## Reproduce first
In a scratch repository with a scratch runtime: a ready ticket, set status in_progress, no terminal, owner go mark. Show `ready --go` omits it and no wake-up line is produced. Keep it as the failing test.

## Decisions already made
- One definition of building, used by readiness everywhere: Herdr reachable -> live labelled terminal only; Herdr unreachable -> status in_progress (fallback), and outputs say the liveness is unknown.
- A stale claim (in_progress, Herdr reachable, no terminal) is ready if otherwise ready. docket does not rewrite the status itself (ticket files change through pull requests); it reports the claim as stale in `ready --json` (a field), `docket check` (a warning line) and the window (card and drawer say "claimed, nothing running"; it sits in Ready, not Building).
- The wake-up fires for a go mark on such a ticket exactly as for any ready ticket, once.
- Do not change how marks are stored: a sibling build (docket-dnc.38) is moving go marks into a store under the git folder and touches the same readiness code. Keep your change in the readiness and liveness logic and expect a merge.
- Never run hc with XDG_RUNTIME_DIR changed; use the existing stub seam for Herdr in tests.
- Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml, crates/docket-platform/tests/boundary.rs.

## Skills
diagnosing-bugs (reproduce, then fix); tdd; verify-before-claiming; code-review (Standards, Spec) against the base.

## Done when
The reproduction passes; acceptance in the ticket; `scripts/gate.sh` passes; a scratch window (workspace 15 silent, scratch runtime) shows the stale claim in Ready with its label, closed and verified.

## Report back
Cause, change, tests, the JSON field added, commit SHAs, gate tail, one capture of the stale claim on the Board under builds/docket-dnc.39/evidence/, and a line for the skills coordinator on whether go-state.py is now redundant. Then send the report path.

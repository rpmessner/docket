# Brief: docket-dnc.30.5 — Pull requests list goes stale

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-stale on fix/docket-dnc.30.5-pulls-refresh. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.30.5 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.30.5/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.30.5 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.30.5/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: ae735a017e849fddf25e181d0eb0b21c0d89a62c (local branch chore/pulls-stale-ticket: main, which now has the Pull requests screen and go marks, plus this ticket). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
Ryan saw a merged pull request still listed and a new one missing for minutes ("48 isn't showing up though"). Make the list and badges fresh enough that he never has to wonder, without hammering gh.

## Second symptom, same ticket
Ryan then clicked Approve on a row and "clicking approve doesn't seem to register anything": the interaction log shows three clicks on the Pulls screen recorded as `click empty space` before a fourth registered as `approved #48`, 26 seconds after the first. Read ~/.local/state/docket/events.jsonl around 1797187040000 to 1797187072000 (read only) for positions. Reproduce through real pointer dispatch at those positions and window size before changing anything: suspects are the button's hitbox versus where it is painted (the list is centred and the window was narrow), a click swallowed while a fetch or re-layout is in flight, or the row being replaced under the pointer. After the fix: one click on the painted button always registers, and the row shows a receipt at once ("Approved ✓ · telling <coordinator>" then the notice result), reusing the question card's receipt presentation, before the row leaves on the next fetch.

## Read first
AGENTS.md; `docket show docket-dnc.30.5` (what happened, acceptance); builds/docket-dnc.30.2/report.md and report-r2.md (how fetching works today: startup, entry, Refresh, four-minute timer on the screen, coalescing); the pulls module and its tests.

## Decisions already made
- Reproduce first with the stub gh: list, then change the stub's output, switch repo, and show the stale row.
- Refetch triggers: entering the screen; switching repo while on it (that repo); after an approval is recorded; Refresh; window activation (gaining focus) if GPUI exposes it; and a background tick for all repos about every 60 s while the window is open, whatever screen is showing, so badges stay honest. Coalesce per checkout, never overlap, back off (for example doubling to a cap of several minutes) after errors, offline or rate limiting, and reset on success. Never block the UI thread.
- The heading shows "read <n>s/min ago" and a busy state while fetching; a failed fetch keeps the last good list, marked stale with the reason.
- A row whose pull request is no longer open disappears on the next fetch; its approval record stays.
- No new dependency. Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml. Keep changes inside the pulls code where possible.

## Skills
diagnosing-bugs (reproduce first); tdd with the stub gh and a controllable clock (no sleeps in tests); verify-before-claiming; code-review (Standards, Spec) against the base.

## Done when
The reproduction fails before and passes after; tests cover each trigger, coalescing and backoff; `scripts/gate.sh` passes; scratch windows on workspace 15, closed and verified.

## Report back
Cause, what changed, the refresh table (trigger, scope, interval), tests, commit SHAs, gate tail. Then send the report path.

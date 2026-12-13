# Brief: docket-b1n — A Go wake-up that times out is retried

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-wakeretry on fix/docket-b1n-wake-retry. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-b1n question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-b1n/report.md, not inside this worktree. Then run `hc send t1 "[docket-b1n report] /home/rpmessner/dev/utils/docket/builds/docket-b1n/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 82e57b6453ba78d8d690dba7492807f629500624 (origin/main; you are already on the branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
When the window cannot deliver a Go wake-up (or an answer or pull request notice) because the coordinator's terminal is busy, the message still arrives, and the owner is not shown a warning for a coordinator that is fine. Read `docket show docket-b1n` (ticket file is in this worktree, uncommitted: commit it first).

## Evidence
The owner saw 'Could not send Go marks for docket. Check the coordinator.' The window's event log (~/.local/state/docket/events.jsonl, read only) has two `wake_failed` events with reason 'hc timed out'. The coordinator terminal was live and in a long tool call both times. The warning persisted and nothing retried.

## Read first
AGENTS.md; docs/specs/docket.md decisions 22b and 22c and the wake-up rules; crates/docket-window/src/wake.rs, the delivery code in docket-core and docket-platform (how hc is invoked, the timeout, what counts as failure); `hc --skill` and `hc send --help` for what send waits for and whether a message to a busy terminal is queued (probe with a terminal you start yourself; never send to terminals you did not start, except your coordinator per the standing rules).

## Decisions already made
- Reproduce first, end to end: a terminal you start that is live but busy longer than the timeout, a scratch window pointed at it, a Go mark, and the failure observed. Say exactly how.
- Find out what the timeout actually means: was the message queued and delivered later anyway (then the bug is a false failure and possibly a duplicate on retry), or dropped? The fix depends on this; report the finding.
- Preferred shape: if hc can hand off a message without waiting for the turn, use that and treat hand-off as delivered. Otherwise retry with backoff while the coordinator still resolves and the ticket is still approved and ready. Never deliver the same wake-up twice; the existing at-most-once receipt stays the guard.
- The warning shows only when no coordinator resolves or retries are exhausted, and clears when a later send succeeds. Its words say what the owner can do.
- Model delivery as a declared table (for example Pending, Sending, Delivered, Retrying, Failed) with a pure step, extending the existing receipt machine rather than adding flags.
- Apply the same to answer and pull request notices, or state why they differ.
- No lint or protected file changes. Scratch windows only on workspace 15 silent with isolated XDG dirs... except you need the real Herdr socket to reach your own test terminal: if isolation and hc conflict, stop and ask the coordinator. Never run hc with XDG_RUNTIME_DIR changed.

## Skills
diagnosing-bugs; tdd; principles (state-machine-skeleton); verify-before-claiming; code-review against the base: Standards, Spec, Risk (duplicate or lost wake-ups).

## Done when
The reproduction fails before and passes after; tests cover busy-then-free, coordinator replaced mid-retry, ticket no longer ready mid-retry, exhausted retries, and warning cleared on success; `scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: the finding about what the timeout meant, what changed, the machine table, tests, what was not verified, commit SHAs, gate tail. Then send the path.

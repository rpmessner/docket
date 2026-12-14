# Brief: docket-dnc.42 — docket stalled: list Go tickets that nothing is moving

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-stalled on feat/docket-dnc.42-stalled. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.42 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.42/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.42 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.42/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 43c2a1b9e92e3e7ab2c5759a5cb776b5b85d49a6 (feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never drive or capture Ryan's own window; never read or write his real config or data folders. Scratch repos with separate XDG config, data and runtime folders at literal paths.
- One commit per shell command where lint configuration differs; plain add-then-commit lines are fine. Stage a merge resolution in its own command before committing.
- A safety hook refuses owner actions unless the target is plainly a scratch git repository outside the owner's config. No shell variables or command substitution in paths. For any PTY probe set SHELL=/bin/sh.
- The same hook refuses a shell script that writes a file when it cannot tell the destination. Write files with your file tool, or one literal destination per command.
- Never call GitHub for a real pull request from a test: use the existing forge fixtures.

## Goal
Docket can name every ticket the owner said Go to that nothing is moving, so a coordinator (and a Stop hook in another repo) can refuse to go quiet while such tickets exist. The ticket (in this worktree, uncommitted: commit it first) is the scope. Read it and docs/specs/docket.md decisions 35 to 38 first.

## Why this exists
On 2026-12-14 six docket tickets had Go and nothing building for hours. docket-dnc.37.3 stayed open only until its integration branch reaches main, with five tickets blocked behind it; docket-dnc.38 was parked on an owner decision nobody filed. Neither showed anywhere.

## What exists
- `crates/docket-core/src/repository.rs`: `Decision` (Undecided / Go(Own | Inherited) / Backlog), `waiting_go`, the hold snapshot; `pickup.rs`, `capacity.rs`, `herdr.rs` (live terminals by `ticket=<id>` label), `question.rs` (questions and owner steps), `pull.rs` and `forge.rs` (open pull requests).
- `docket ui state` already carries per-repo data the window renders; the Go tab and status line were last changed in decisions 35 to 37.

## Decisions already made
- One pure function in docket-core derives, per open non-epic ticket with Go (own or inherited), an `Accounted` value. Make it one enum so a ticket cannot be both: `Building { terminal }`, `Asked { question or step id }`, `Held { reason }`, `InReview { pull }`, `BlockedBy { ticket, its reason }`, `Stalled { why }`. Order of precedence as listed. `BlockedBy` is accounted for only when the blocker is itself accounted for; a blocker that is stalled makes the blocked ticket `Stalled` with the blocker named as the cause. A closed blocker does not block. Guard against dependency cycles.
- A blocker without Go (undecided or backlog) is not this command's business: the blocked ticket is then `Stalled` with "blocked by <id>, which has no Go" only if the blocker is undecided; if the blocker is in Backlog the ticket is accounted for as waiting behind the backlog. Say in the report if the code shows a better rule, and ask before changing it.
- InReview: an open pull request whose title, body or head branch names the ticket id, from the same forge read the Pull requests tab uses. With no forge data available (offline, no forge), this reason is absent and the output says the pull request read was skipped; do not call GitHub in tests.
- Herdr missing or unreachable: the Building reason is absent, the output says terminals were not read, and the command still succeeds.
- Command: `docket stalled [--json]`, read-only, in the checkout. Human output: one line per stalled ticket with id, title and the reason in plain words, grouped under the root cause when several are stalled behind one blocker; then a one-line count. `--json`: every Go ticket with its `Accounted` value, plus `skipped` notes. Exit 0 always on success, also when tickets are stalled (a hook reads the JSON); 2 on invalid arguments or failure. Add it to the command catalog, help and `docket --skill`.
- Window: `stalled` (count and list) in `docket ui state`; the status line shows "N stalled" only when N > 0; the Go tab gets a "Stalled" group above "Not ready yet" listing them with the reason. No new buttons. Do not change the coordinator control or the Decision type.
- Fixture test of the 2026-12-14 shape: a ticket open with Go and no build that blocks a chain of five, plus one lone Go ticket: all seven stalled, the five grouped under the first. Then add in turn a hold, an open question, a labelled live terminal (recording Herdr) and a fixture pull request, and each flips to accounted for along with its chain.
- Captures at 658 and 1198 of the Go tab with the Stalled group and the status line count; ux-critique.
- No lint or protected file changes. Spec decision (next free number: 39) and README.

## Skills
principles (state-machine-skeleton, illegal states unrepresentable); tdd at the core function and the command; ui-patterns; ux-critique; verify-before-claiming; code-review against the base: Standards, Spec, Risk (public command output read by a hook).

## Done when
Every acceptance box in the ticket holds with evidence; `scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path (later rounds report-r2.md and so on): the enum and precedence table, the command's human and JSON output on the fixture, captures, tests, commit SHAs, gate tail, a Try it block. Then send the path.

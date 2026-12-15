# Brief: docket-fq7

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-approvalhead on fix/docket-fq7-approval-tied-to-head. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-fq7 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-fq7 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-fq7/report.md, not inside this worktree. Then run `hc send t1fx "[docket-fq7 report] /home/rpmessner/dev/utils/docket/builds/docket-fq7/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
An approval covers the version of the pull request the owner looked at, and nothing later. Found 2026-12-14: pull request 67 carries an Approve from the day before, when it held one change; about sixty pull requests have merged into its branch since, and the merge guard would still allow it. The approval record names only the URL.


## Read first
- `AGENTS.md`; `tickets/docket-fq7.md` in this worktree.
- `crates/docket-core` `Question::approves`, question records and replay, the Pull requests tab in `crates/docket-window/src/pulls/` (where Approve is pressed and what it knows about the head), `.agents/skills/verify-merge/` (repaired by docket-n19, merged: 0 discrepancies).
- Read only, do not edit: `~/dev/dotfiles/agents/claude-hooks/merge-approval.py` and the pi guard `~/dev/utils/skills/pi/house-guard/index.ts`, which mirror the rule.
- `docs/specs/docket.md` on pull request approval.


## Tickets
docket-fq7. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `verify-merge` skill (this ticket changes exactly what it checks). `tdd` on the predicate as a table; rendered tests for the new tab state at 658 and 1198.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against b7c4fcc7fb5684e7d854cc3fe94c9cbf4dc190e4: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Owner answer, 2026-12-14 (docket-q-528a8f311e39a978): "No: any change asks again." Any new head, including a clean update from the base branch, ends the approval.
- Pressing Approve records the head commit the window was showing. The predicate approves only when the pull request's current head equals the recorded head.
- A pull request whose head moved after approval shows as "Approved at an earlier version" with the number of new commits, and offers Approve again; it counts as waiting on the owner again (badge and notices).
- Old records without a head: they approve only a pull request that is already merged; an open one asks again. No rewriting of old records.
- Record format: an added optional field; older docket versions must still read new records or the report says exactly what breaks.
- The two guards live in other repos and must change in step, or they will keep allowing stale approvals (or, if they read the new field strictly, refuse everything). Do not edit them. Deliver: the exact rule, the record shape, and a proposed patch for each as text in the report, and extend the verify-merge fixtures so the comparison FAILS against the current guards for a moved head (expected until they are updated) and say so plainly. If the comparison shows anything else unexpected, stop and send me a blocker: this is security-relevant.
- How the guard learns the current head at merge time (it sees only a command line and a URL) is the crux: propose it (for example the guard asks `gh` for the head and compares), with its failure mode being refusal.
- The coordinator routine will change with this (a branch updated after approval needs a fresh Approve); write that into `docs/coordinator.md`.


## Scope and boundaries
- Allowed: `crates/docket-core/`, `crates/docket-cli/`, `crates/docket-window/`, `.agents/skills/verify-merge/`, `docs/specs/docket.md`, `docs/coordinator.md`, `README.md`. Never run a real `gh pr merge`; never touch real question records; guards are fed data only, in a temporary home. Do not edit the dotfiles or skills repos.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Functions stay under the lint's 100 lines.
- This is the owner's working desktop and several builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Scratch windows per AGENTS.md. Never drive, capture or close the owner's own window. Captures use made-up data.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. Merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate; ask me if a sibling's merged change collides.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-fq7 devserve up`; otherwise use the launch owner docket-approvalhead. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-fq7/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- Predicate table tested: same head approves; moved head does not; old record with open pull request does not; old record with merged pull request does.
- Rendered tests and captures (made-up data) of the stale state at both widths.
- verify-merge updated; its result against today's guards stated exactly.
- Proposed guard patches and the record shape in the report for the dotfiles and skills coordinators.
- Spec and coordinator doc updated.
- A `## Try it` block for the owner.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

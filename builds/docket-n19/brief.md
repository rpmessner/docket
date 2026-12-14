# Brief: docket-n19

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-verifier on fix/docket-n19-verify-merge-harness. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-n19 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-n19 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-n19/report.md, not inside this worktree. Then run `hc send t1fx "[docket-n19 report] /home/rpmessner/dev/utils/docket/builds/docket-n19/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
The merge approval comparison works again. `.agents/skills/verify-merge/verify-merge.py` exists to prove that docket's approval rule and the two guards that enforce it (the dotfiles Claude Code hook and the pi house-guard) agree. Today it reports all 573 cases as discrepancies, on the integration branch too, so it proves nothing.


## Read first
- `AGENTS.md`; `tickets/docket-n19.md` in this worktree.
- `.agents/skills/verify-merge/` (skill text and script).
- Read only, do not edit: `~/dev/dotfiles/agents/claude-hooks/block-dangerous-shell.sh`, `merge-approval.py` and `test_merge_approval.py` there; `~/dev/utils/skills/pi/house-guard/index.ts` and its test. The wrapper now reads its payload on file descriptor 3, runs the merge check only when the file `require-merge-approval` exists in the docket config folder under the home directory, and passes the command through a shared parser.
- `crates/docket-core` `Question::approves` (the rule being mirrored).


## Tickets
docket-n19. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `diagnosing-bugs`: reproduce first (`python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"`, niced), then find why the direct Python policy answers allow for everything while the wrapper and pi answer deny for everything, before changing anything.
- `verify-merge` skill itself.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against ef4412100a67f01591d664a8adebcd3f123a2ff4: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Coordinator's finding, for calibration: the installed hook does enforce. Fed data only, it refused merge commands for pull requests with no approval and allowed ones with an owner approval. So expect a harness fault (how each side is invoked, the switch file missing from the harness's temporary home, the checkout config the wrapper reads), not a guard that fails open. If you find a real disagreement between the rule and a guard, stop and send me a blocker with the exact case: that is a security finding and goes to the owner.
- The harness always runs the guards inside a temporary home it builds; it never reads or writes the real config, the real question store or the real switch file.
- "One side gives the same answer for every case" is reported as a harness fault with its own exit code and message, not as N discrepancies.
- Update the pinned commits in the skill text to the versions you verified against.
- Do not put it in `scripts/gate.sh` (protected, and it needs two other repos). Say in the skill text who runs it and when.


## Scope and boundaries
- Allowed: `.agents/skills/verify-merge/`, and tests for it. Nothing in `crates/` unless you find the rule itself wrong, in which case stop and ask. Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Do not edit the dotfiles or skills repos. If the fix belongs there, write the exact proposed change in the report.
- Never run a real `gh pr merge`, and never feed a guard anything but data in a temporary home.
- This is the owner's working desktop and several builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; the full gate once at the end. No ticket label on scratch terminals.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-n19 devserve up`; otherwise use the launch owner docket-verifier. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-n19/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- Root cause stated with evidence.
- Zero discrepancies against the current dotfiles hooks and pi guard, or each remaining one explained as a real finding and reported to me before the report.
- The all-same-answer case is reported as a harness fault; tested.
- Skill text updated (pins, invocation, who runs it).
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.
- No `## Try it` for the owner is needed; say so in the report.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

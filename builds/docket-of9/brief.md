# Brief: docket-of9

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-approvalcutover on feat/docket-of9-approval-cutover. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-of9 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-of9 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. Do not build it.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-of9/report.md, not inside this worktree. Then run `hc send t1fx "[docket-of9 report] /home/rpmessner/dev/utils/docket/builds/docket-of9/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Slice 2 of the single approval record: the docket side of the cutover. When the owner presses Approve, the window writes the one v1 record for that pull request URL and head, exactly once; docket's own readers judge by that record. The two merge guards live in other repos and switch in step with this; your job is docket's half plus the exact contract and comparison they need, staged so that at no moment a merge can pass without the owner's Approve for that exact pull request and version.


## Read first
- `AGENTS.md`; `tickets/docket-of9.md` in this worktree; `docs/specs/pull-approval.md` in full (the cutover section and the owner's decisions docket-q-88a102cd1dc3aebb, docket-q-cf8903288794d3be, docket-q-0aaf023751e6a369); `builds/docket-uj3/report.md` in the main checkout `/home/rpmessner/dev/utils/docket` (slice 1: the reader, its assumptions, and its "Slice 2" notes).
- Slice 1 code: `crates/docket-core/src/pull/receipt.rs`, `pull/receipt/store.rs`, `crates/docket-cli/src/pull.rs`. Today's writer and readers: `crates/docket-core/src/question/record.rs` (`approves`), `question/store.rs`, `crates/docket-window/src/pulls/approval.rs` and `pulls/decision.rs` (the Approve clicks), `crates/docket-core/src/pull/sent_back.rs`.
- The guards as they are (read-only for you): `$HOME/dev/dotfiles/agents/claude-hooks/` (`merge-approval.py`, `block-dangerous-shell.sh`) and `$HOME/dev/utils/skills/pi/house-guard/index.ts`; `.claude/skills/verify-merge/SKILL.md` and `.agents/skills/verify-merge/`.
- Both file guards now refuse agent writes under `<git common dir>/docket/approvals/` and the docket data folder's `approvals/` (dotfiles dot-ue4, skills sk-gu6, both merged). Your tests must use scratch repos and a temporary HOME and data folder; never write an approval in a real store.


## Tickets
docket-of9. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at three seams: the writer (publish once, atomically, under the store lock; concurrent clicks publish once), the window's Approve path through rendered input tests (real pointer clicks, as the existing approval tests do), and the CLI verdict (`pull show --json`).
- The cutover is a state machine: declare its states and what each reader accepts in each state as a table (house rule: state machine skeleton, `docket-fsm`). The spec decides the states; if it leaves one open, stop and ask.
- `security-audit` for the review: enumerate every path by which a merge could be authorized and show each is closed or unchanged. `verify-before-claiming` before the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 900cbd39c9d8ece066b5acd9f1af6af3d9dde0f3: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- One approval record per pull request; it names the exact URL and head, by owner, from the window. Any change to the head asks again. Old open pull requests ask again: no conversion of old approvals, no dual writes.
- Agents never write an approval. The owner role remains an assertion made by the window.
- The approval-question check stays (owner decision): do not remove the existing question-based path in this slice; the guards compare.
- Send back stays a separate record and path.
- Watched (watch-only) repos stay refused for agent merges until the exact-version tests pass identically on both guards. No writes into a watched checkout.
- Merges are paused during the cutover: the coordinator will not merge anything in this repo between the moment the writer switches and the moment both guards read the new record. Design for that: the docket change must be safe to install while the guards still read the old question record (they keep passing or refusing exactly as today), and safe after they switch. State plainly in the report which order of installs is safe and which is not.
- Guards read a verdict from the installed docket CLI, not the files directly, unless the spec says otherwise: write the "Contract for the guards" section in the spec so it can be read alone (command, JSON keys, exit codes, what refuses), since the dotfiles and skills coordinators will build from it. Send that section's path to the coordinator as soon as it is stable, before the rest is finished: `[docket-of9 contract] <path>`.
- Extend `.agents/skills/verify-merge/` so the comparison covers the new record across positive and negative cases, including a racing push (head changes between check and merge), empty error output from `gh`, and duplicate pins. It must be runnable against guard paths that do not read the new record yet and report that as "not switched", not as a pass.
- Nothing the owner sees changes in this build (see Design). The spec says the window and notices should refer to pull requests by URL: do NOT do that here. Keep every visible string, card, receipt line and notice exactly as it is; rendered captures before and after must be identical, and a test should show it. List in the report what the spec wants changed visibly, as a follow-up design ticket for the coordinator to file. If the cutover cannot work without a visible change, stop and tell the coordinator.


## Scope and boundaries
- Allowed: `crates/docket-core/src/pull*`, `question/` read paths and the Approve write path, `crates/docket-window/src/pulls/`, `crates/docket-cli/src/pull*`, tests, the two specs, `.agents/skills/verify-merge/`.
- Not allowed: anything in dotfiles or skills (read only); any real approval store; any real `gh pr merge`.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under the lint limit of 100 lines. `crates/docket-cli/src/args/tests.rs` and `crates/docket-cli/tests/fixtures/help.txt` cover every command: add any new or changed one to both.
- This is the owner's working desktop and other builds are running (docket-jei restores colours in window files, docket-n63 adds a question kind in `question/`): keep your edits to `question/` minimal and say in the report which lines overlap. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close: the coordinator does those.
- Merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-of9 devserve up`; otherwise use the launch owner docket-approvalcutover. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-of9/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- Concurrent clicks publish one record; an old open pull request asks again; Send back is untouched; no write lands in a watched checkout; the question check still works. Each is a named test.
- The verify-merge comparison reports zero mismatches for docket's side across the cases above and says clearly for each guard whether it has switched.
- The report gives the safe install order for docket, dotfiles and skills, what happens if they are installed in the wrong order, and how to roll back.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

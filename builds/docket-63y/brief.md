# Brief: docket-63y

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-pullshowdocs on fix/docket-63y-pull-show-after-merge. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-63y --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-63y question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-63y/report.md, not inside this worktree. Then run `hc send t1fx "[docket-63y report] /home/rpmessner/dev/utils/docket/builds/docket-63y/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
State, test and document two small things agents keep tripping on: what `docket pull show <url> --json` reports once a pull request is merged, and who may run `docket check --clean-closed <id>`.


## Read first
- `AGENTS.md`; `tickets/docket-63y.md` in this worktree (the report and the later notes that narrow it).
- `crates/docket-core/src/pull.rs`, `pull/`, `question/record.rs` (`approves`), the `pull show` and `check` commands in `crates/docket-cli/src/`, `docs/specs/docket.md` and `docs/specs/pull-approval.md` for what is already said, and the text printed by `docket --skill`.


## Tickets
docket-63y. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the question store seam for the two-approval case (an older approval with no head, then one with a head): which record does each reader pick? And at `pull show --json` for a merged pull request.
- `writing-for-agents` for the help and `--skill` wording.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 36f690204183ed3f848a322ee000d966e83870cd: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Skills closeout never reads `pull show`; it was fixed separately. Nothing here changes what a merge guard reads.
- Do not overload `approved`: after a merge nothing is left to approve, so `approved` stays as it is. If the merged state is worth reporting, add a separate key (for example the state and, when known, whether the merged head is the approved head). Say in the report what you chose and why.
- `docket check --clean-closed <id>` is run by coordinators, in the main checkout, for a ticket that is already closed there; it only removes the leftover mark of closed work. Say so in `docket check --help`, in `--skill`, and in the warning that tells people to run it.


## Scope and boundaries
- Allowed: the files above, their tests, the two specs, help text and fixtures.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under the lint limit of 100 lines.
- Another build (docket-uj3) is adding a new verdict key to `pull show --json` in the same files. Keep your change to `pull show` small and additive, and name your key so it cannot be confused with an approval verdict.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window.
- Never run a real `gh pr merge`; tests use scratch repos and stand-ins for `gh`.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close: the coordinator does those.
- `crates/docket-cli/src/args/tests.rs` holds a table of every command path and `crates/docket-cli/tests/fixtures/help.txt` the default help (lines at most 80 characters, at most 30 lines): a new or changed command must be added to both.
- Merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-63y devserve up`; otherwise use the launch owner docket-pullshowdocs. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-63y/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- Both cases are tests; the spec states the answer; the JSON key is documented.
- `docket check --help`, `--skill` and the warning say who runs `--clean-closed` and where.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

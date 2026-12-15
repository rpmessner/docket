# Brief: docket-uj3

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-approvalrecord on feat/docket-uj3-approval-record. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-uj3 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-uj3 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-uj3/report.md, not inside this worktree. Then run `hc send t1fx "[docket-uj3 report] /home/rpmessner/dev/utils/docket/builds/docket-uj3/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Slice 1 of the single approval record: a versioned validator that reads one approval record for one pull request and head, the storage layout for both kinds of repo (tracked and watch-only), and a live verdict from `docket pull show <url>`. Nothing is switched: Approve keeps writing exactly what it writes today and both merge guards keep reading what they read today.


## Read first
- `AGENTS.md`; `tickets/docket-uj3.md` in this worktree; `docs/specs/pull-approval.md` in full (the design, with the owner's decisions docket-q-88a102cd1dc3aebb, docket-q-cf8903288794d3be, docket-q-0aaf023751e6a369). The spec's slice list says what belongs to slice 1; later slices are out of scope.
- `crates/docket-core/src/question/record.rs` (`approves`, `validate`, `decode`), `question/store.rs`, `forge.rs` (`pull_identity`), `crates/docket-core/src/pull.rs` and `pull/`, `crates/docket-cli/src/` pull commands.
- `.claude/skills/verify-merge/SKILL.md` and `.agents/skills/verify-merge/`: the existing check of the approval predicate against both guards. It passed today against the live guards (441 file sets, 136 command checks, 0 discrepancies).


## Tickets
docket-uj3. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the validator's public function (bytes or a parsed record in, a verdict enum out) and at `pull show --json`.
- The validator is a decision table: declare it as data (house rule: state machine skeleton, `docket-fsm` where a machine fits), every refusal a named reason.
- `security-audit` mindset for the review: nothing may let a merge through without the owner's Approve for that exact pull request URL and that exact head.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 36f690204183ed3f848a322ee000d966e83870cd: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- One approval record per pull request; an approval does not survive any change to the head ("No: any change asks again").
- Never pass: malformed, ambiguous (more than one candidate), stale (head differs), unavailable (cannot read the live head), question-only (a question about merging is not an approval) and records in an older version.
- History stays readable: existing approval questions still load and display; they simply do not pass the new validator.
- Keep the existing approval-question check working unchanged in this slice.
- Agents never write an approval; the owner role stays an assertion made by the window, as today.


## Scope and boundaries
- Allowed: `crates/docket-core/src/pull*`, `question/` (read paths only, no behaviour change to what Approve writes), `crates/docket-cli/src/` for `pull show`, tests, `docs/specs/pull-approval.md` and `docs/specs/docket.md` where they must state what was built, `.agents/skills/verify-merge/` only to add cases for the new validator.
- New protected paths (the folders the record lives in) need the owner's approval in the file guard, which lives in other repos. Do not edit anything outside this worktree. When you know the exact paths, stop and send them to the coordinator with one sentence each on why; continue with everything that does not depend on the answer.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under the lint limit of 100 lines.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window.
- Never run a real `gh pr merge`, never answer or create approval records in the real stores; tests use scratch repos and a temporary HOME.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close: the coordinator does those.
- `crates/docket-cli/src/args/tests.rs` holds a table of every command path and `crates/docket-cli/tests/fixtures/help.txt` the default help: a new or changed command must be added to both.
- Merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-uj3 devserve up`; otherwise use the launch owner docket-approvalrecord. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-uj3/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- The exact owner record for the exact URL and head passes in both stores; each never-pass case is a named test.
- `docket pull show <url> --json` reports the new verdict under its own key, without changing the existing `approved` key.
- Existing approval history round-trips byte for byte.
- The verify-merge script still reports 0 discrepancies against `$HOME/dev/dotfiles/agents/claude-hooks` and `$HOME/dev/utils/skills/pi/house-guard/index.ts`.
- The report lists what slice 2 needs (the cutover) and every assumption the validator makes.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

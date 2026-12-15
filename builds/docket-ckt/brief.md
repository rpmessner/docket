# Brief: docket-ckt

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-sixanswers on feat/docket-ckt-six-answers. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-ckt --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-ckt question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. Do not build it.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-ckt/report.md, not inside this worktree. Then run `hc send t1fx "[docket-ckt report] /home/rpmessner/dev/utils/docket/builds/docket-ckt/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Work approval slice 1: one shared check in core that says, for any ticket, which of the six required answers are present and which are missing, so the command line (slice 2) and the Work approvals card (slice 3) will agree. This slice adds the check only: nothing refuses, nothing a user sees changes.


## Read first
- `AGENTS.md`; `tickets/docket-ckt.md` in this worktree (written in the six parts itself); `docs/specs/work-approval.md` in full (the six parts and their order, the refusal table with exact diagnostic text, the three example ticket bodies, the owner's decisions by question id).
- The case that motivated it: `tickets/docket-av0.md` (must fail the check).
- How tickets are parsed today: the ticket record and Markdown body handling in `crates/docket-core/src/` (`rg -n 'fn parse|frontmatter|body' crates/docket-core/src/ticket* | head -30`), the existing `docket check` validations, and how labels are read (`design`).
- Skills: `tdd`, `codebase-design` (one deep module with a small interface), `verify-before-claiming`.


## Tickets
docket-ckt. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at one public seam: a pure function from a ticket (frontmatter and body) to a verdict: complete, or an ordered list of gaps, each a closed enum variant that maps to the spec's exact text. Table-test every row of the spec's refusal table.
- Cases the ticket names: replay docket-av0 (fails) and a short complete chore (passes); both scope lines missing together; headings that appear only inside code blocks or under Notes must not count (test against the Markdown structure, not a text search); an empty answer; answers out of order; "Visual change" must be exactly Yes or No, and Yes without the `design` label (or the label without Yes) is a conflict.
- The gaps are data: one table of part → heading → diagnostic, used for both detection and messages, so slices 2 and 3 cannot drift.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 96ae2cff22b2daee15d980cf1076cb18b97dc780: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- All six parts for every ticket type, chores included; no draft bypass (owner decisions in the spec).
- This slice does not change ticket storage, Go writes, any command's output or exit code, or the window. Do not wire the check into `new`, `update`, `check` or the card: export it and stop.
- The spec marks slice 2 "Visual change: Yes" although it changes only command-line text. Decide from the spec what was meant; correct that line in `docs/specs/work-approval.md` or add one sentence explaining it, and say which in the report.
- The spec's first heading is "For you". Use the spec's headings exactly.


## Scope and boundaries
- Allowed: a new module in `crates/docket-core/src/` (suggest beside the ticket record) with its tests; `docs/specs/work-approval.md` for the correction above.
- Other builds are active in core: docket-of9 (`pull/`, question read paths), docket-axl (hold and step commands), docket-oa6 (step record). Stay in your own module.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under 100 lines.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-ckt devserve up`; otherwise use the launch owner docket-sixanswers. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-ckt/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- The table tests pass, including docket-av0 failing and the three example bodies from the spec passing.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

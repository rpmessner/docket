# Brief: docket-gkh

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-launchercontract on feat/docket-gkh-launcher-contract. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-gkh --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-gkh question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-gkh/report.md, not inside this worktree. Then run `hc send t1fx "[docket-gkh report] /home/rpmessner/dev/utils/docket/builds/docket-gkh/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Design approval slice 4, docket's side: pin the contract that the skills launcher and close-out now depend on, so a docket change cannot silently break them. The skills side is already live (its ticket sk-1el: launch and publish require a kind-design question with the owner's pick, `design_approved` true, and `proposal` and `approved_option` matching the brief line `TICKET QUESTION PROPOSAL OPTION`).


## Read first
- `AGENTS.md`; `tickets/docket-gkh.md` in this worktree; `docs/specs/design-approval.md`: the launch and publish rules and Build slices item 4.
- `crates/docket-core/src/question/design.rs` and the CLI `question show --json` output; the reusable fixture in `crates/docket-window/src/questions/design/tests.rs` (`Fixture::approved()`, described in `builds/docket-kln/report.md` in the main checkout `/home/rpmessner/dev/utils/docket`, section "Reuse the approved scratch fixture").
- The consumers, read-only, in `/home/rpmessner/dev/utils/skills/skills/dispatch/scripts/`: `launch.py`, `closeout.py` and their tests: find every docket command they run and every JSON field they read for design approval (`rg -n 'design_approved|approved_option|proposal|question show|pull show|ready --go' /home/rpmessner/dev/utils/skills/skills/dispatch/scripts | head -60`). Do not edit that repo.
- `.agents/skills/verify-merge/` in this repo as the model for a checked cross-repo contract.
- Skills: `tdd`, `verify-before-claiming`.


## Tickets
docket-gkh. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- CLI contract tests in `crates/docket-cli/tests/` with scratch repos and a temporary HOME, comparing JSON exactly for: an approved design question (fields and types the launcher reads), an unanswered one, an answered Neither, a written answer, a superseded proposal, a changed proposal after the pick, a question on a different ticket than the one launched (the wrong-ticket case: the JSON must let the caller tell), and an ordinary choice question (design fields null: the unmarked path is preserved).
- One documented list of those fields as the contract (in the spec or the built-in skill text), with the test named beside it.
- Then run the real skills scripts against a scratch docket store, read-only on their side, to observe: launch refused for a design-labelled ticket without a pick, allowed with the matching line, refused for a line naming another ticket's question; publish refused for a marked pull request body that lacks its lines. Record each observed refusal and allow verbatim in the report (the skills coordinator wants them for its own ticket). If running their scripts needs anything written outside a temporary directory, stop and ask.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 8dc1f5a891573b469f60122a7c6f22e3a9124c68: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- No behaviour change in docket is expected. If a consumer reads something docket does not guarantee, or a spec field is missing from the JSON, report it with a proposed fix; fix it here only if it is a docket-side defect within `question show`.
- Known defect to confirm and fix if small: `docket hold <ticket> --waits-on <design question id>` is refused with "expected an open question or step in a configured repo" although the design question is open. Reproduce in a scratch repo; fix with a test if the cause is the hold target lookup not recognising kind design.
- Nothing a user sees changes.


## Scope and boundaries
- Allowed: `crates/docket-cli/tests/`, small fixes in `crates/docket-cli/src/` or `crates/docket-core/src/` for the defect above, `crates/docket-cli/src/skill.txt`, `docs/specs/design-approval.md`.
- Other builds are active in `docket-cli` and `docket-core` (docket-2jf dispatch, docket-1cb pull check, open pull request 180 ticket writes). Keep edits local; merge `origin/feat/docket-dnc.37.3-split-desk` before the final gate.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under 100 lines.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; the full gate once at the end. No ticket label on scratch terminals. Tests never touch the real question store.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-gkh devserve up`; otherwise use the launch owner docket-launchercontract. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-gkh/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- The contract tests pass and the field list is documented.
- The observed launcher and close-out refusals and allows are in the report.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

# Brief: docket-w6z

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-approvalspec on docs/docket-w6z-pull-approval-spec. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-w6z --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-w6z question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-w6z/report.md, not inside this worktree. Then run `hc send t1fx "[docket-w6z report] /home/rpmessner/dev/utils/docket/builds/docket-w6z/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
A short spec that answers one design question so the owner can choose: should approving a pull request write one kind of record instead of two? Today a docket repo gets a `confirm` question with a `pull` field, a watched repo gets a separate JSON approval record, merging needs a four-field check by two guards outside this repo, and `question new` refuses certain words to keep agents from filing merge asks.


## Read first
- `AGENTS.md`; the ticket file `tickets/docket-w6z.md` in this worktree.
- `docs/specs/docket.md` on pull request approval, questions and watched repos; `crates/docket-core` question records, `Question::approves`, the watch approval store and `pull` commands; `crates/docket-window/src/pulls/`; `.agents/skills/verify-merge/`; `docs/coordinator.md`.
- Read only: `~/dev/dotfiles/agents/claude-hooks/merge-approval.py`, `~/dev/utils/skills/pi/house-guard/index.ts`.
- `tickets/docket-fq7.md` and, if present in the main checkout, `/home/rpmessner/dev/utils/docket/builds/docket-fq7/report.md`: that build (still running) ties approvals to the head commit and keeps both records. Your spec starts from its result.


## Tickets
docket-w6z. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tight-spec`, `design-pack` (data and flow views), `codebase-design` (where the seam goes), `grilling` on your own draft. No code.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against a2617f64d81a3049d6184ea45f22a4620e24ce97: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- This comes from an outside design critique (2026-12-14) that sampled about twenty captures, some of them old. The ticket in this worktree quotes its claim. First re-check the claim against the current code and a fresh offscreen capture; if it is already fixed or wrong, say so in the report and fix only what is still true.
- This is a document only: `docs/specs/pull-approval.md`. No code, no record changes, no guard changes.
- Lay out the options honestly, including "keep two records": for each, the record shape, what the window writes on Approve and Send back, what `docket pull show <url>` would print, what each guard reads at merge time and how it fails closed, how old records are treated, what happens across machines (the remote window approves far pull requests in a later slice), and the migration.
- State what the word filter in `question new` protects against and whether each option still needs it.
- End with the decisions that are the owner's, written as questions with a recommendation each. Do not file questions: send them to me as `[docket-w6z question]` in one message and I file them.
- Security-relevant: an option that could let a merge through without the owner's Approve for that exact pull request and version is not an option; say which checks prove that.


## Scope and boundaries
- Allowed: `docs/specs/pull-approval.md` only. Do not edit the dotfiles or skills repos.
- Sibling builds from the same critique run now in the window crate: docket-2cn (colours in `theme.rs`), docket-nxw (filter controls and gutters), docket-9hn (label wording), docket-rex (CLI help). Later: docket-av0 (project badges), docket-phy (Board chrome, coordinator line), docket-akf.1 (Go tab wording). Stay inside your own ticket; a neighbouring oddity goes in the report, not in the diff.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under the lint's 100 lines.
- This is the owner's working desktop and several builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window. Captures use made-up data, offscreen.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. Merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate; ask me if a sibling's merged change collides.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-w6z devserve up`; otherwise use the launch owner docket-approvalspec. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-w6z/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- The spec exists, with options, a recommendation, the guard contract and proposed build slices (title, body, acceptance, blockers) in the report.
- Open decisions sent to me.
- No `## Try it`: say so.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

# Brief: docket-rex

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-clihelp on fix/docket-rex-cli-help. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-rex --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-rex question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-rex/report.md, not inside this worktree. Then run `hc send t1fx "[docket-rex report] /home/rpmessner/dev/utils/docket/builds/docket-rex/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
`docket --help` fits one screen and is grouped by what the reader is doing; migration plumbing is out of the way. Today it prints 58 lines, parking lives under three verbs (`triage park`, `park-unmarked`, `go --clear`), and `go --help` carries migration notes.


## Read first
- `AGENTS.md`; the ticket file `tickets/docket-rex.md` in this worktree.
- `crates/docket-cli/src/catalog.rs` and how help text is generated; `docket --help`, `docket --skill`, and each verb's `--help` on the installed binary; `README.md` command sections; `guard/` expectations that pin command text (read only).
- `rg -n 'docket (park-unmarked|go --migrate|triage|check --clean)' ~/dev/utils/skills ~/dev/dotfiles` (read only) to see what agents and hooks call.


## Tickets
docket-rex. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the CLI seam: help output as text fixtures; every existing command line still parses to the same job (a table test over the catalog). `ui-patterns` for help wording.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against a2617f64d81a3049d6184ea45f22a4620e24ce97: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- This comes from an outside design critique (2026-12-14) that sampled about twenty captures, some of them old. The ticket in this worktree quotes its claim. First re-check the claim against the current code and a fresh offscreen capture; if it is already fixed or wrong, say so in the report and fix only what is still true.
- No verb is removed or renamed and no behaviour changes: this is help and grouping only. Every command line that works today works after.
- Default help: grouped by intent (read tickets; change tickets; questions and steps for the owner; approval; builds and capacity; setup), at most about 30 lines, each line one plain sentence.
- Migration and repair verbs (`go --migrate`, `park-unmarked`, `check --clean-go`, and any other you find) move to one help topic, for example `docket help migration`, and out of the default list and out of `go --help`.
- The three ways to park: do not merge them. In help, show one way for the owner (the triage verb) and name the other two where they belong (repair; removing approval). If you think a verb should be removed or renamed, put the proposal in the report for the owner.
- `docket --skill` is what agents read: keep it complete and correct, and list every line that changed for the skills coordinator.
- If `guard/` pins help or usage text that must change, stop and send me the exact line: the owner approves that edit.


## Scope and boundaries
- Allowed: `crates/docket-cli/` (catalog, help, tests), `README.md`, `docs/specs/docket.md` where it lists commands. Do not edit the skills or dotfiles repos.
- Sibling builds from the same critique run now in the window crate: docket-2cn (colours in `theme.rs`), docket-nxw (filter controls and gutters), docket-9hn (label wording), docket-rex (CLI help). Later: docket-av0 (project badges), docket-phy (Board chrome, coordinator line), docket-akf.1 (Go tab wording). Stay inside your own ticket; a neighbouring oddity goes in the report, not in the diff.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under the lint's 100 lines.
- This is the owner's working desktop and several builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window. Captures use made-up data, offscreen.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. Merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate; ask me if a sibling's merged change collides.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-rex devserve up`; otherwise use the launch owner docket-clihelp. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-rex/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- Before and after `docket --help` in the report, with line counts.
- Table test: every catalog command still parses; help topics tested.
- Lines of `--skill` that changed, listed.
- A short `## Try it` for the owner (two commands).
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

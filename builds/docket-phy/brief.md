# Brief: docket-phy

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-narrowwindow on fix/docket-phy-narrow-window. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-phy --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-phy question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-phy/report.md, not inside this worktree. Then run `hc send t1fx "[docket-phy report] /home/rpmessner/dev/utils/docket/builds/docket-phy/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
In a narrow window the first ticket is in the top third: the heading that repeats the selected tab is gone, an empty Board lane takes no column, and the coordinator is stated once, in one place, with one action.


## Read first
- `AGENTS.md`; the ticket file `tickets/docket-phy.md` in this worktree; `docs/specs/docket.md` for the Board, the top bar, the footer and the coordinator line.
- The Board header and lanes, the top bar and the footer under `crates/docket-window/src/` (`rg -n 'coordinator|Start coordinator|Resume' crates/docket-window/src`), and `crates/docket-core/src/coordinator.rs` for the states the line can show.


## Tickets
docket-phy. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the rendered seam (658 and 1198 logical px), measuring where the first card starts. `ux-laws` and `ui-patterns` for the single coordinator line and its one action.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 22823c52c967efce78b3fe6e6bb81fbf96837bab: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Source is an outside design critique (2026-12-14) made from older captures. Re-check each claim against the current window with a fresh offscreen capture first; fix only what is still true and say what was already fixed.
- The coordinator line: one place, one sentence, one button. Which place and which button for each state (none running, ended, covered by the global coordinator, covered with the dead-terminal warning from docket-v4f, parked) is a table in the spec; propose it in the report. The states come from `Route`; do not add state.
- An empty lane collapses; its count stays readable in the legend so the owner still sees "Blocked 0".
- This worktree is based on the one-number branch (docket-av0, pull request 158) with the dead-coordinator branch (docket-v4f, pull request 156) merged in; both sit on park-project (145). None is merged yet. docket-av0 removed colour from non-status uses: do not reintroduce it.
- docket-akf.1 runs now on the same base and owns Board card placement for a build whose turn ended, Go tab wording and steps wording. You own Board chrome (heading, lanes) and the coordinator line. If a card must move lanes, that is theirs.


## Scope and boundaries
- Allowed: `crates/docket-window/src/` (Board header and lanes, top bar, footer, coordinator line), `docs/specs/docket.md`, `README.md` if it describes these.
- Not yours: the macOS builds (docket-lqi.*: window options, fonts, theme source), docket-4bo.13 (machines; it adds far coordinator controls, keep the local line's shape reusable), docket-akf.1.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under the lint limit of 100 lines.
- This is the owner's working desktop and several builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window. Captures use made-up data, offscreen.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close. Merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate; ask me if it collides.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-phy devserve up`; otherwise use the launch owner docket-narrowwindow. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-phy/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- Each claim re-checked and stated.
- A rendered test that the first card starts in the top third at 658; empty lanes take no column; one coordinator line per state.
- Before and after captures at 658 and 1198.
- The coordinator table in the spec.
- A `## Try it` block for the owner.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

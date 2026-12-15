# Brief: docket-2cn

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-typehierarchy on fix/docket-2cn-type-hierarchy. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-2cn --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-2cn question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-2cn/report.md, not inside this worktree. Then run `hc send t1fx "[docket-2cn report] /home/rpmessner/dev/utils/docket/builds/docket-2cn/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Text in the window has a visible hierarchy: secondary text is clearly quieter than titles, and blue marks what you can act on, not every title. Today foreground is `#cdd6f4` and muted `#bac2de` (almost the same), and accent and "closed" are the same blue.


## Read first
- `AGENTS.md`; the ticket file `tickets/docket-2cn.md` in this worktree.
- `crates/docket-window/src/theme.rs` in full (the theme follows the desktop palette with fallbacks: understand both paths), every use of `muted`, `accent`, `closed` and link colour across `crates/docket-window/src/`.
- `docs/specs/docket.md` on theme and colour.


## Tickets
docket-2cn. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` on the theme as a table: for the fallback palette and for at least one light and one dark desktop palette, muted against background meets 4.5:1 and differs from foreground by a stated minimum; closed differs from accent. Rendered tests at 658 and 1198. `ux-laws` (hierarchy, contrast) and `ui-patterns`.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against a2617f64d81a3049d6184ea45f22a4620e24ce97: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- This comes from an outside design critique (2026-12-14) that sampled about twenty captures, some of them old. The ticket in this worktree quotes its claim. First re-check the claim against the current code and a fresh offscreen capture; if it is already fixed or wrong, say so in the report and fix only what is still true.
- Decide by role, not by hex value: primary text, secondary text, action/link, closed/finished, and the status colours. Derive muted from the palette so it works for any desktop theme, light or dark.
- Blue is for things you can act on. Ticket titles that open a ticket are links and may stay blue only if they read as the row's action; propose the rule, apply it consistently in Board, List, Go, Backlog and Answered, and show the before and after. If the choice between "titles are primary text" and "titles are links" is a matter of taste you cannot settle from the spec, send me `[docket-2cn question]` with two small captures; do not guess.
- Do not change what the status colours mean; docket-av0 owns that.


## Scope and boundaries
- Allowed: `crates/docket-window/src/` (theme and the call sites of those roles), `docs/specs/docket.md`, `README.md` if it documents colours.
- Sibling builds from the same critique run now in the window crate: docket-2cn (colours in `theme.rs`), docket-nxw (filter controls and gutters), docket-9hn (label wording), docket-rex (CLI help). Later: docket-av0 (project badges), docket-phy (Board chrome, coordinator line), docket-akf.1 (Go tab wording). Stay inside your own ticket; a neighbouring oddity goes in the report, not in the diff.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under the lint's 100 lines.
- This is the owner's working desktop and several builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window. Captures use made-up data, offscreen.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. Merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate; ask me if a sibling's merged change collides.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-2cn devserve up`; otherwise use the launch owner docket-typehierarchy. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-2cn/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- Claim re-checked and stated.
- Contrast table tested for fallback, one light and one dark palette.
- Before and after captures of Board, Go and Backlog at both widths, dark and light.
- A `## Try it` block for the owner.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

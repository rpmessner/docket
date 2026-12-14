# Brief: docket-9hn

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-plainlabels on fix/docket-9hn-plain-labels. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-9hn --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-9hn question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-9hn/report.md, not inside this worktree. Then run `hc send t1fx "[docket-9hn report] /home/rpmessner/dev/utils/docket/builds/docket-9hn/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Labels say what the owner can do or say nothing. Three cases: "Parked date unknown" repeated on every Backlog row; Timeline legend marks ("Last commit", "Status since") that no row shows; the stalled reason "no build, open question, owner step, hold or pull request", which reads as a list of what the ticket has.


## Read first
- `AGENTS.md`; the ticket file `tickets/docket-9hn.md` in this worktree.
- Backlog rows, the Timeline legend and the Stalled section under `crates/docket-window/src/`; `crates/docket-core/src/stalled.rs` (the reason string) and `crates/docket-cli` stalled output; `README.md` JSON examples for `stalled`.
- `rg -n 'no build, open question' ~/dev/utils/skills` to see whether the skills repo reads that text (read only).


## Tickets
docket-9hn. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the rendered seam (658 and 1198) and the CLI seam for the stalled text. `ui-patterns` for wording.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against a2617f64d81a3049d6184ea45f22a4620e24ce97: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- This comes from an outside design critique (2026-12-14) that sampled about twenty captures, some of them old. The ticket in this worktree quotes its claim. First re-check the claim against the current code and a fresh offscreen capture; if it is already fixed or wrong, say so in the report and fix only what is still true.
- A field is not shown only to say it is unknown: drop the filler, keep the date when there is one.
- The legend lists only marks that are drawn in the current view.
- The stalled sentence reads as a state: "Nothing is working on this" (or better; propose). If the skills repo matches on the old string, leave the JSON `reason` value as it is and change only what the window shows, and say so; if nothing reads it, change both and list the JSON change in the report.
- docket-8oi and docket-s1m just changed the Stalled and Approved rows (8oi is merged; s1m is in a pull request): merge the tip first and do not touch pickup or hold logic.


## Scope and boundaries
- Allowed: `crates/docket-window/src/` (those three places), `crates/docket-core/src/stalled.rs` text only, `crates/docket-cli` output text, `docs/specs/docket.md`, `README.md`. Do not edit the skills repo.
- Sibling builds from the same critique run now in the window crate: docket-2cn (colours in `theme.rs`), docket-nxw (filter controls and gutters), docket-9hn (label wording), docket-rex (CLI help). Later: docket-av0 (project badges), docket-phy (Board chrome, coordinator line), docket-akf.1 (Go tab wording). Stay inside your own ticket; a neighbouring oddity goes in the report, not in the diff.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under the lint's 100 lines.
- This is the owner's working desktop and several builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window. Captures use made-up data, offscreen.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. Merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate; ask me if a sibling's merged change collides.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-9hn devserve up`; otherwise use the launch owner docket-plainlabels. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-9hn/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- Claim re-checked and stated for each of the three.
- Rendered tests and before and after captures at both widths.
- Whether any JSON text changed, stated for the skills coordinator.
- A `## Try it` block for the owner.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

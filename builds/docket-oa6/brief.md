# Brief: docket-oa6

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-richsteps on feat/docket-oa6-rich-steps. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-oa6 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-oa6 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. Do not build it.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-oa6/report.md, not inside this worktree. Then run `hc send t1fx "[docket-oa6 report] /home/rpmessner/dev/utils/docket/builds/docket-oa6/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
A design pass for the Your steps tab so that a step's instructions can be rich: several ordered actions, commands the owner copies one at a time, what he should see after each, notes, links, pictures. This round ends with rendered options for the owner to pick from. Nothing that changes the installed window is merged from this round.


## Read first
- `AGENTS.md`; `tickets/docket-oa6.md` in this worktree (the owner's words and what a step should be able to contain).
- How steps work today: `crates/docket-window/src/steps.rs` and its rendered tests under `crates/docket-window/src/input_tests/` (`rg -n 'steps' crates/docket-window/src/input_tests -l`), `crates/docket-core/src/` for the step record and `docket step create|show|done` in `crates/docket-cli/src/`, and the steps sections of `docs/specs/docket.md`.
- Real steps to design against (wording only; do not copy private details): `docket step ls --json` in the main checkout `/home/rpmessner/dev/utils/docket` shows what agents actually write. Typical shape: "Run <command> and report <result>" with a follow-up line. Note what was hard to follow in them.
- The look: `builds/docket-jei/herdr-match.md` and `builds/docket-jei/pretty-direction.md` in the main checkout if present (a reference for matching Herdr's look and iconography is being written there; the owner wants docket to match Herdr and to use colour that carries information, and dislikes grey minimalism). `docs/specs/design-approval.md` for how a design proposal is presented.
- Skills: `design-pack`, `ux-laws`, `ui-patterns`, `ux-critique`.


## Tickets
docket-oa6. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- This round is renders, not behaviour: use the existing offscreen capture harness (`rg -n 'DOCKET_STEP_SHOTS' crates/docket-window/src`) with made-up steps. A throwaway spike in this worktree is fine; it is not merged.
- If a step gains internal progress (actions done one by one), sketch its states as a table in the page (house rule: state machine skeleton), to be built with `docket-fsm` in the next round.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 900cbd39c9d8ece066b5acd9f1af6af3d9dde0f3: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Two or three rendered options at 658 and 1198 wide, each showing the same four made-up steps: a one-line step; a five-action step with commands and an "expect to see" line per action; a step with a picture; a step meant for another machine (`work_mac`). For each option show the list (resting) and one step opened, plus Done, Cannot do and Add result.
- A step's content must stay plain data an agent can write from the command line: propose the fields for `docket step create` (for example repeated `--action`, `--run`, `--expect`, `--note`, `--image`), and what docket should refuse (one long paragraph where actions were meant, a command without an expected result). Existing steps must still read and display.
- Each command block has its own Copy. Copying never marks anything done.
- Pictures open in the existing slideshow; image URLs follow the rule in `docs/specs/design-approval.md`.
- Colour and marks follow the Herdr reference where it exists; do not invent a third style. If it is not there yet, use the current look and say so on the page.
- Write `/home/rpmessner/dev/utils/docket/builds/docket-oa6/design.html` with images in `design/` beside it: side by side, labelled, relative paths, no network scripts, made-up data only, a short recommendation at the top and the proposed fields at the bottom. (Writing these evidence files in the main checkout is allowed; nothing else there.) Then send the coordinator `[docket-oa6 design] <path>` and wait. The coordinator presents it to the owner; his pick starts the build round.


## Scope and boundaries
- Allowed in this round: a spike under `crates/docket-window/src/` used only to render, and the page. Do not commit the spike as if it were the feature; if you commit it, the commit message says "spike for design pass".
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window. Captures are offscreen with made-up data.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close.


## Browser checks
Confirm every image path in `design.html` resolves. No preview service.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-oa6 devserve up`; otherwise use the launch owner docket-richsteps. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-oa6/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- The page exists with the options, the four steps in each, the proposed fields and refusals, and the coordinator has the path.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

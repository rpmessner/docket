# Brief: docket-q90

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-scopecard on feat/docket-q90-scope-card. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-q90`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-q90 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-q90 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under /home/rpmessner/dev/utils/docket/builds/docket-q90/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-q90 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-q90/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-q90 report] /home/rpmessner/dev/utils/docket/builds/docket-q90/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-q90: a card on Work approvals shows the ticket's whole proposal before the owner approves it, in the layout he picked, "Layout B": every answer under its own heading, with Touches and Leaves alone each in a shaded box so what changes and what stays put stand apart. A ticket with gaps says "Not ready", names what is missing in a red line and has no Approve; "Approve all ready" says how many are ready and how many are not; Approve and Move to Backlog come after the answers.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-q90` in the main checkout `/home/rpmessner/dev/utils/docket`); `docs/specs/work-approval.md`.
- The approved pictures: `/home/rpmessner/dev/utils/docket-assets/docket-q90/<change>/layout-b.png` for the changes full-658, full-1198, risk-658, risk-1198, mix-658, mix-1198, new-658, new-1198, and the mockup report `builds/docket-q90/report.md` in the main checkout (how they were drawn, exact colours and sizes).
- Work approvals as it is: `crates/docket-window/src/go/` (rows, the tinted design callout, gaps, the Approved section added by docket-2nt, which this worktree already contains), `crates/docket-core/src/work_approval.rs` (the seven answers, `Gap`).


## Tickets
docket-q90. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at these seams: the card model built from a ticket (which answers appear, in which order, gaps, whether Approve is offered), the "Approve all ready" counts, and headless window tests that render the queue at 658 and 1198 and click Approve and Move to Backlog on a long card.
- `verify-before-claiming` and `code-review` (Standards, Spec, Risk) before the report. `ui-patterns` for the not-ready wording.
- Evidence: for each of the eight change names, `before.png` (this worktree's base, same fixture and width) and `after.png` (your build), offscreen with made-up data, under `builds/docket-q90/evidence/<change>/` in the main checkout; crops at logical size; every file unique; none identical to a mockup file. Compare each after with the picked mockup and list every difference in the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 476f9ea42c63f8bb641ea79beba1a4dd28e98357: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Owner picked "Layout B" (docket-q-74bbb1bf4ff6e7c3). The Compact layout is not built.
- Only a complete, unchanged ticket can receive Go; actions come after the answers so a risk cannot hide behind a fold. No Show more on the answers.
- Bullets in Touches and Leaves alone render as bullets; a single line renders as a line.
- The Approved section, Stalled listing, pickup, the ticket reader and project counts keep their behaviour.


## Scope and boundaries
- Allowed: `crates/docket-window/src/go/`, the card model where it lives, their tests and capture fixtures; `docs/specs/work-approval.md` if the card's description there changes.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This worktree is based on the docket-2nt branch (approved work below the queue), which is being published now; if it changes before merging I will tell you to merge it again.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=4`, `RUST_TEST_THREADS=4`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window; no real approvals, no owner flag.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-q90 devserve up`; otherwise use the launch owner docket-scopecard. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-q90/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-q90 docket-q-74bbb1bf4ff6e7c3 e8940eb2c7d2a49831bbf1610cf1d8c49b3d23c29c4de9e016a2b49ba210c043 Layout B


## Done when
- `scripts/gate.sh` exits 0, the worktree is clean, and the report (Try it, Evidence with the eight pairs, differences from the mockups, review, Not verified, commits) is sent as `[docket-q90 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

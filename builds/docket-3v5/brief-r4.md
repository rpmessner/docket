# Brief: docket-3v5

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-listsign on feat/docket-3v5-list-approved-sign. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-3v5`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-3v5 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-3v5 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-3v5/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-3v5 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-3v5/report-r4.md, not inside this worktree. Then run `hc send t1fx "[docket-3v5 report] ~/dev/utils/docket/builds/docket-3v5/report-r4.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-3v5: the List no longer draws the approval note as a third line over the next row. An approved ticket shows a small green circle-check in its own narrow column just left of the state; the words move to a tooltip and the reader. The owner picked "Sign beside the state" on the third round.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-3v5` in the main checkout `~/dev/utils/docket`).
- The approved pictures: `~/dev/utils/docket-assets/docket-3v5/narrow3/sign.png` and `wide3/sign.png`.
- The round-three report `builds/docket-3v5/report-r3.md` in the main checkout: its measurements (column positions, clearances, the 18 px priority slot, the "Approved" legend beside the ticket count) are the specification for this build; round two's report (`report-r2.md`) explains the 3 px state misalignment the fixed priority width removes.


## Tickets
docket-3v5. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` with the headless window tests, written first and failing on the base: with the round's stress data (160-character title, 90-character epic, id `docket-dnc.37.17`, Building, P0–P4, "Changed 12d ago") at 548, 658 and 1198: no text run crosses its row's top or bottom edge or enters the next column; shortened text ends inside its cell with at least 8 px clearance; the sign is present exactly for tickets with a Go (own or inherited) and absent otherwise; the state word starts at the same x on every row; hovering the sign shows "Approved" or "Approved via <id>" in a tooltip that is not laid out inside the row; the sign has an accessible name with the same words; the legend appears beside the count; rows keep one height; click, sort and filter behaviour unchanged.
- The owner twice rejected pictures because text overlapped. The overlap assertions above are the point of this ticket: keep them as permanent tests, not capture-time checks.
- Reader: the round used the reader's existing approved sign in green where the reader draws it grey. The reader's sign is being changed by another branch (pull request 218, already green there); do not touch `drawer.rs` beyond removing the List's use of `go_marker` if it lives there. Check the other machine's List (`machines/view/tickets.rs`): if it shows the same note in a fixed-height row, give it the same column; if not, leave it and say so.
- `verify-before-claiming` and `code-review` (Standards, Spec, Risk) before the report.
- Evidence: for `narrow3` (658) and `wide3` (1198), `before.png` (this worktree's base, same fixture: it shows the overlap) and `after.png`, whole window, offscreen, the round's made-up data, under `builds/docket-3v5/evidence/<change>/` in the main checkout; every file unique, none identical to a mockup, each at most 9,000,000 pixels. List every difference from the picked mockups in the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 3b661f4a68712a1a4203917d413e2d1c026f909b: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Owner picked "Sign beside the state" (docket-q-c00ecc3fd8c9bf46). No words are added to a row. Rows stay one height.
- Priority gets a fixed-width slot so the state column lines up.


## Scope and boundaries
- Allowed: `crates/docket-window/src/list/`, the List's use of the marker helper, tests and capture fixtures, the spec line for the List.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This is the owner's working desktop. Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=4`, `RUST_TEST_THREADS=4`. If picture-loading tests fail only during the full gate, rerun them alone before concluding anything. No ticket label on scratch terminals. Never drive, capture or close the owner's own window.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send`.
- Before the final captures: merge `origin/feat/docket-dnc.37.3-split-desk` and commit.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-3v5 devserve up`; otherwise use the launch owner docket-listsign. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-3v5/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-3v5 docket-q-c00ecc3fd8c9bf46 4a7fe0b72f73fc65812548a416daf2d4270f235ec38eff1b99edbf4a8e9d2220 Sign beside the state


## Done when
- `scripts/gate.sh` exits 0, the worktree is clean, and the report (Try it, Evidence with the two pairs, differences from the mockups, review, Not verified, commits) is sent as `[docket-3v5 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

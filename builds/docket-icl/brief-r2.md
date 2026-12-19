# Brief: docket-icl

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-picreason on feat/docket-icl-picture-reasons. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-icl`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-icl --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-icl question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-icl/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-icl images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-icl/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-icl report] ~/dev/utils/docket/builds/docket-icl/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-icl: when a pull request's design picture cannot be checked, the card and the list row show one row per failed picture with a mark, the plain reason and what happens next; Retry appears only on a failure that trying again can fix, shows that it is trying, and is disabled meanwhile. The owner picked "Picture list". He reported "the retry button does nothing" on a picture that was over the viewer's pixel limit.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-icl` in the main checkout `~/dev/utils/docket`).
- The approved pictures: `~/dev/utils/docket-assets/docket-icl/<change>/list.png` for size658, size1198, retry658, retry1198, and the mockup report `builds/docket-icl/report.md` in the main checkout: its "Why Retry appears to do nothing" and "Failure inventory" sections name every failure path and file, and its Risk line lists what a real build must do.


## Tickets
docket-icl. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` with the existing headless window tests and the image seam (fake fetch and decode results): validation keeps every picture's failure instead of stopping at the first; each failure is classified as data into replace (no Retry), retry (Retry) or setup (fix sign-in, gh, remote: neither a picture fault nor a Retry on the picture; keep today's wording for those unless it is misleading); too large gives the pixel count and the limit, too wide or tall gives the dimension and limit, over the byte limit gives that; never invent dimensions the decoder could not read; a download failure shows Retry, pressing it shows the trying state with Retry disabled, and the row updates on success or failure; a late completion for an older attempt cannot overwrite a newer state; two failures on one card both show, Retry on the download row only; after success the normal checklist returns; the list row and the expanded card agree.
- State machine: per-picture states (checking, replace, retry, trying, passed) and events as a `docket-fsm` table with effects as data, per the house rule; do not grow booleans.
- When a send-back is otherwise available for that pull request, the reason text goes into the send-back record with the same words (numbers without grouping commas, as the delivery sanitizer requires). No new notice, no automatic send, no change to when Send back is offered.
- `verify-before-claiming` and `code-review` (Standards, Spec, Risk) before the report.
- Evidence: for each of the four change names, `before.png` (this worktree's base, same fixture and width) and `after.png`, offscreen with made-up pull requests, under `builds/docket-icl/evidence/<change>/` in the main checkout; every file unique, none identical to a mockup, each at most 9,000,000 pixels. List every difference from the picked mockups in the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against ce9aa6222badb3aa9e5f71476740ffed2fd13da1: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Owner picked "Picture list" (docket-q-3a04a7d50800b138): one row per failed picture; red cross = must be replaced, amber arrows = can retry, blue spinner = trying now; bundled Lucide icons, no text glyphs; at 658 the reason sits under the picture name, at 1198 in a second column.
- Wording as pictured: "Too large: N pixels. Limit: 9,000,000. The coordinator must replace it." and "Download failed." / "Retrying download…". Other replace reasons follow the same pattern: what is wrong, the limit where there is one, who fixes it.
- The size limits do not change, nor which pictures the checklist requires, nor Approve and Send back rules.
- A failed download that keeps failing stays retryable; do not guess that it is permanent.


## Scope and boundaries
- Allowed: `crates/docket-window/src/pulls/` (design, images, checklist, view, decision only where the row needs the new states, forge image fetch classification), a new fsm table, the core send-back record text only as described above, tests and capture fixtures, spec lines for the pull request screen.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This is the owner's working desktop and other builds may be running. Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=4`, `RUST_TEST_THREADS=4`. If picture-loading tests fail only during the full gate, rerun them alone before concluding anything. No ticket label on scratch terminals. Never drive, capture or close the owner's own window. No real network fetches in tests.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-icl devserve up`; otherwise use the launch owner docket-picreason. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-icl/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-icl docket-q-3a04a7d50800b138 cf8b85970f6e691d7fbd7a972294f50b0c9689365e442c8179b66c51031e7f67 Picture list


## Done when
- `scripts/gate.sh` exits 0, the worktree is clean, and the report (Try it, Evidence with the four pairs, differences from the mockups, review, Not verified, commits) is sent as `[docket-icl report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

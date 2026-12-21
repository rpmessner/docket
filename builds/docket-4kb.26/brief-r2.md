# Brief: docket-4kb.26

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-divider on feat/docket-4kb.26-divider-cursor-only. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-4kb.26`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-4kb.26 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-4kb.26 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-4kb.26/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-4kb.26 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-4kb.26/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-4kb.26 report] ~/dev/utils/docket/builds/docket-4kb.26/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build the owner's pick for the divider between the two panes: Cursor only. Nothing is painted on the divider under the pointer or while dragging; only the cursor changes. The owner: "not a big fan of the way the center draggable section highlights when you drag it; i think just the cursor change is enough, herdr does not have anything like this".


## Read first
- `AGENTS.md`; the ticket (`docket show docket-4kb.26`) and the answered question (`docket question show docket-q-df4b3ef4d513867e`) in the main checkout `~/dev/utils/docket`.
- The mockup round's report at `builds/docket-4kb.26/report.md` in the main checkout. Its branch is gone; what it found is all you need: `divider_ink` returns no ink, and the ring uses `.focus_visible` in place of `.focus`, keeping `track_focus` and `kit::ring`. Write it fresh; no option switch, no Hairline code, no snapshot override.
- `crates/docket-window/src/divider.rs`: `divider_ink`, `divider_view`, the focus ring through `crate::kit::ring`, the keyboard path. Base tip is 3467222.
- The `tdd` and `verify-before-claiming` skills.


## Tickets
docket-4kb.26. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Window tests at 1198 first, failing on the base: pointer over the divider paints no fill; mid-drag paints no fill; the cursor style is the column resize cursor in both; after a pointer click and after a pointer drag ends, no focus ring is drawn; reached by F6 and by Tab the ring is drawn and Left and Right still move the divider; Escape still cancels a drag; the saved width is unchanged in behaviour.
- The ring must depend on how focus arrived (keyboard, not pointer). Use what the kit or GPUI already offers for that before inventing state; if you need new state, make it part of the divider's existing state machine, not a loose flag, and say what you chose.
- Remove what becomes dead (the Hover and Dragging inks) rather than leaving unused paths; warnings are denied.
- Check the narrow layout (658) is unaffected.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 34672225a513a1627368135e02a238eb3e3cafe9: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Cursor only, as pictured in `docket-4kb.26/divider-hover-1198/cursor-only.png` and `divider-drag-1198/cursor-only.png` on the `pr-assets` branch (commit b315ca6).
- The keyboard focus ring stays, as in `divider-drag-1198/keyboard.png`.


## Scope and boundaries
- Allowed: `divider.rs` and its tests; an additive change in `kit.rs` only if needed, and tell me first.
- Running beside you: the Mac check scripts (docket-lqi.4, `scripts/`). Stay out of it.
- Never push, open a pull request, close a ticket, or touch the owner's live window or records. Made-up data only. Do not use broad `git restore` or `git checkout` of paths; if a guard blocks a command, ask me, never retry in another shape. Do not copy ticket files into the worktree.
- Questions to me as `[docket-4kb.26 question] ...` with `hc send t1fx`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-4kb.26 devserve up`; otherwise use the launch owner docket-divider. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-4kb.26/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-4kb.26 docket-q-df4b3ef4d513867e 65485c206b9914c7630de0228f2945ec46ba385c035191413eb46e5ae72bce5d Cursor only


## Done when
- `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exits 0 after merging `origin/feat/docket-dnc.37.3-split-desk`, the worktree is clean and committed, before and after captures through `Request::Shot` are saved in the main checkout under `builds/docket-4kb.26/evidence/divider-hover-1198/{before,after}.png` and `builds/docket-4kb.26/evidence/divider-drag-1198/{before,after}.png` (check each by eye: a direct `shot()` draws the gap as a focused blue bar), and the report (what changed, the tests, how the ring knows focus came from the keyboard, anything different from the picture, review, Not verified, a Try it for the owner) is sent as `[docket-4kb.26 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

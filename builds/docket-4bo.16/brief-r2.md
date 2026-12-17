# Brief: docket-4bo.16

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-fargo on feat/docket-4bo.16-far-go. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-4bo.16`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then only the gates named under Done when for paths you touched. Builds never run the Python 3.9 check. Publish runs every gate.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-4bo.16 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-4bo.16 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-4bo.16/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-4bo.16 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-4bo.16/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-4bo.16 report] ~/dev/utils/docket/builds/docket-4bo.16/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build the owner's pick for the other machine's tab: Same, marked. The far tab gains the local tab's own controls, in the same places, acting on the other machine's docket: approving work (single, epic, Approve all ready with preview), opening a proposal, the Undo receipt, Remove Go, Move to Backlog and Bring back, both build limits, and stale triage; plus one persistent line under the machine strip, "Actions apply to NAME only.", and receipts that name the machine.


## Read first
- `AGENTS.md`; `docket show docket-4bo.16`, its parent `docket-4bo`, and the answered question `docket question show docket-q-126111732cc60ad6` in the main checkout `~/dev/utils/docket`.
- The round's report `builds/docket-4bo.16/report.md` in the main checkout: its control table is the scope (every "Yes" row is in; every "No" row is out). The round's branch is gone; write the code fresh.
- The pictures on `pr-assets` at commit d94e10a, `docket-4bo.16/<change>/same-marked.png` for far-go-658, far-go-1198, far-limits-658, far-limits-1198, far-triage-658, far-triage-1198.
- `docs/specs/remote.md` (R11 to R13b), `crates/docket-core/src/remote/actions.rs` (`act`, receipts), `crates/docket-core/src/remote.rs`, the far views in `crates/docket-window/src/machines/`, and the local controls to reuse in `crates/docket-window/src/go/`, the footer limit control and the Timeline triage rows. Base tip is 75fe1c4.
- The `tdd` skill.


## Tickets
docket-4bo.16. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Core first: each far operation (`mark_go`, `batch_go`, `clear_go`, `park_ticket`, `bring_back`, `set_limit`, `still_wanted`, `close_stale`, and Undo of this window's receipts) is an `act` request with a versioned receipt, rechecked on the far side under its lock against the version the window showed; a stale version is refused and writes nothing. Test each with a fake far machine, including refusal, replay and an unknown build state.
- The window reuses the local components, fed by the far snapshot. No copied component: if a local component needs a seam for its data source, add the seam, keep the local behaviour byte-identical, and prove it with the existing local tests.
- Keep in Backlog is shown disabled with the one shared line "Keep in Backlog is not available from another machine yet."; finished-epic close and owner-request Undo are not offered on the far tab.
- Never fall back to the local checkout when the far machine is unreachable: controls disable with the reason.
- Rendered tests at 658 and 1198 for the six changes; rows in the row size table; Tab order matches local.
- After a far write, the open window asks the far docket to recheck and deliver its notices; the desktop alert here says which machine.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 75fe1c4d00e4e142cb0870549e49fe04338ab02a: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Same, marked. Not Same.
- The rest of the far tab's layout is docket-21m, not this ticket.
- Pull approval stays on its own machine.


## Scope and boundaries
- Allowed: the far `act` operations and receipts, the far views, seams in local components, and their tests.
- Three Mac builds are running (docket-lqi.5, lqi.8, lqi.14) in other files; tell me before touching `crates/docket-cli/src/ui*` (lqi.5 changes the ui argument parser).
- Never contact a real far machine; fake far machines and scratch stores only. Never use the owner flag against the real store. Never push, open a pull request, close a ticket, or touch the owner's live window or records. If a guard blocks a command, ask me, never retry in another shape. Do not copy ticket files into the worktree.
- This is a large slice: if it will not fit, stop at a clean green point after the core operations and their tests, commit, and report what remains, rather than leaving the window half-wired.
- Questions to me as `[docket-4bo.16 question] ...` with `hc send t1fx`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-4bo.16 devserve up`; otherwise use the launch owner docket-fargo. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-4bo.16/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-4bo.16 docket-q-126111732cc60ad6 dd95253dd0aba1cf2268cccc0e91ddaaa074373a2738fafcec9347725c8f043f Same, marked


## Done when
- `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exits 0 after merging `origin/feat/docket-dnc.37.3-split-desk`, the worktree is clean and committed, before and after captures through `Request::Shot` with the round's made-up machine and data are saved in the main checkout under `builds/docket-4bo.16/evidence/` as `<change>-before.png` and `<change>-after.png` for the six changes (for far-limits and far-triage, before is today's far tab at that width), with a `manifest.json` beside them of the form `[{"change":"docket-4bo.16/far-go-658","before":"far-go-658-before.png","after":"far-go-658-after.png"}, ...]`, and the report (what changed, the operations and their refusals, the tests, anything different from the picture, review, Not verified, and an owner trial with disposable tickets on work_mac as one exact step) is sent as `[docket-4bo.16 report] PATH`.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

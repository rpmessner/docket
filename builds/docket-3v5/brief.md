# Brief: docket-3v5

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-listrows-round on design/docket-3v5-list-rows. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-3v5`, at most five at a time. No other child sessions.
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
- Write your report to ~/dev/utils/docket/builds/docket-3v5/report.md, not inside this worktree. Then run `hc send t1fx "[docket-3v5 report] ~/dev/utils/docket/builds/docket-3v5/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Design round, mockups only, for docket-3v5: in the List view an approved ticket's note ("Approved" or "Approved via docket-lqi") is a third line in a row sized for two, so it is drawn over the next row's title. The owner reported it with a screenshot: "this page doesn't format correctly, the list view on the left". Show where the note should sit so every row is one height. Nothing from this branch merges.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-3v5` in the main checkout `~/dev/utils/docket`).
- The design round rules in the `dispatch` skill (`launch.md`, Design round; `closeout.md`, step 3) and the `design-pack`, `ui-patterns` and `ux-laws` skills.
- The cause, to confirm with file references in the report: `crates/docket-window/src/list/view.rs` gives each row `.h(px(44.))` inside a `uniform_list` and adds `Self::go_marker(...)` (`drawer.rs::go_marker`, wording from `go.rs::wording`) as a third child under the title and the id/epic line. Check the same note on the other machine's list (`machines/view.rs`, "Approved via") and say whether it overlaps too.


## Tickets
docket-3v5. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- No product tests in a design round. Prefer honest captures from a throwaway prototype over static drawings; say which you used. First reproduce the overlap in an offscreen capture and include it as the first panel of each picture.
- Two options, rows staying 44 px: (A) the note joins the second line after the id and epic ("docket-lqi.3 · The docket window runs on macOS · Approved via docket-lqi"), the epic name shortening first; (B) the note becomes a small chip in the row's right-hand columns beside the state, with its own fixed width. Same words in both; the bundled approved icon may replace the word "Approved" only if the words stay readable somewhere on the row.
- Each option at 658 and 1198 with made-up data of realistic length: a dozen rows mixing approved directly, approved through an epic with a long id, not approved, long titles that must shorten, all four states; one row selected.
- Colour carries information: the note must not look like a state (Blocked, Ready, Building) and must be distinguishable from the muted id line; every colour from the theme.
- One PNG per picture under this worktree's `.pi/design/docket-3v5/<change>/<file>.png`, change names short and lower-case, one file per option in each change folder, at most 16 pictures in total, each file unique.
- Send `[docket-3v5 images]` with the option names, change names and file list, and wait for the pinned commit from me before writing the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against b6527d180fd1ad76ffb6688e7f2aba1f57caf905: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Row height for other tickets, sorting, filters and click behaviour do not change. The wording of the note does not change.
- Variable-height rows are out: the list is virtualised with one height.


## Scope and boundaries
- Allowed: prototype edits under `crates/docket-window/src/list/` and `drawer.rs` and capture fixtures, and `.pi/design/`. Throwaway: nothing here is published.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=3`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window; captures are offscreen with made-up data only.
- Do not create, copy or edit ticket files, and do not copy the ticket into this worktree. No push, no pull request, no ticket close.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-3v5 devserve up`; otherwise use the launch owner docket-listrows-round. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-3v5/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
Design round: mockups only


## Done when
- The images are sent, I have returned the pinned commit, and the report lists the cause, whether the other machine's list has the same fault, each option, each change and one `Image: URL` line per picture.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

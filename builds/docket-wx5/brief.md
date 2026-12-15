# Brief: docket-wx5

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-fastpics on fix/docket-wx5-fast-pictures. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-wx5 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-wx5 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under /home/rpmessner/dev/utils/docket/builds/docket-wx5/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-wx5 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-wx5/report.md, not inside this worktree. Then run `hc send t1fx "[docket-wx5 report] /home/rpmessner/dev/utils/docket/builds/docket-wx5/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Pictures on question and pull request cards appear at once when seen before and within about two seconds the first time, however many there are. Today each is fetched from GitHub by its own `gh` call (about 0.4 s, measured), one after another, the saved copy expires after an hour although addresses are commit-pinned, and switching questions starts over.


## Read first
- `AGENTS.md`; `tickets/docket-wx5.md` in this worktree.
- `crates/docket-window/src/pulls/images.rs` (`load`, the one-hour cache check, `load_description`), `pulls/forge/image.rs` (`fetch_image`, `endpoint`), `questions/design.rs` (`load_design`: a sequential `for job in jobs` loop; `Review` replaced when the card changes), `crates/docket-core/src/forge.rs` (`image_repo`).
- Skills: `diagnosing-bugs` (measure before and after), `tdd`.


## Tickets
docket-wx5. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Measure first with a fake `gh` that sleeps 400 ms: time to all-loaded for 16 pictures, and the number of fetches on a second open. Put both numbers, before and after, in the report.
- Cache: an address pinned to a full commit id never expires; anything else keeps today's expiry. Bound the folder by total size (500 MB), oldest first; the existing full-address check against collisions stays.
- Fetch several at once (a small fixed limit, 6), pictures in view or clicked first; a stale card's results are dropped as today.
- Keep loaded pictures when switching between questions and back (bounded in memory; say how).
- Local read: when the picture's repository is a watched project whose checkout (or a sibling worktree of it) contains that commit, read the blob with git by commit and path and skip the network. Verify commit and path exactly; never read a working-tree file.
- The rule that every pictured option must have loaded before a pick is unchanged; test it still holds with concurrent loads and a failed one.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against c2ec924e8316dff29ef890cbcac38eb87303b69b: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- No visible change: loading and failed states look as they do now.
- One GitHub origin and the size limits stay.


## Scope and boundaries
- Allowed: the picture loading and cache code named above, tests.
- Another build (docket-u7y, later) will change how design options share a Before picture; keep your edits to loading and caching.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under 100 lines.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window. Test data files are `.txt` or Rust. Never run owner flags from your shell.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-wx5 devserve up`; otherwise use the launch owner docket-fastpics. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-wx5/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- Measured before/after in the report, zero fetches on a second open, tests pass, the gate exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

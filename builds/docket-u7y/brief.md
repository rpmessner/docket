# Brief: docket-u7y

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-designpics on fix/docket-u7y-design-pictures. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-u7y --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-u7y question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-u7y/report.md, not inside this worktree. Then run `hc send t1fx "[docket-u7y report] ~/dev/utils/docket/builds/docket-u7y/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Fix what the owner hit while picking designs on the new design question card: switching back to the first option in the picture viewer did nothing; every option opened on an identical Before picture so switching looked broken; and nothing stops a Before/After pair from being two unrelated screens. This round: reproduce and fix the switch-back defect (no visible design change), and produce mockups for how a shared Before is shown. The stored-shape change and the visible change wait for his pick.


## Read first
- `AGENTS.md`; `tickets/docket-u7y.md` in this worktree (the owner's report and the known causes).
- The card and viewer: `crates/docket-window/src/questions/design.rs` (`show_design`), `questions/design/view.rs` (`design_toolbar`), `questions/design/tests.rs`, `input_tests/design.rs`, `viewer.rs`, `pulls/images.rs`. A reader of the code suggested, unverified: `show_design` returns silently when `self.question(id) != Some(&r.card)` (a stale card after the repo is re-read) or when `r.viewer(...)` errs, so a click after a re-read is dropped with no message.
- The proposal model: `crates/docket-core/src/question/design.rs` (options map change names to ordered image URL lists; images must be unique across the proposal), `docs/specs/design-approval.md`.
- Consumers of that shape, read-only: the contract tests in `crates/docket-cli/tests/tests/design/launcher.rs` (open pull request 183, branch `origin/feat/docket-gkh-launcher-contract`) and the pull request check being built in docket-1cb.
- The paired viewer (pull request 181, branch `origin/feat/docket-h46-paired-viewer`) and the Herdr look (pull request 182, branch `origin/fix/docket-jei-colours-back`) both touch the viewer and are not merged. Merge both locally before you start so you fix the code that will ship.
- Skills: `diagnosing-bugs` (reproduce first, at the rendered level, as the owner experienced it), `tdd`, `design-pack`.


## Tickets
docket-u7y. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Round 1a, defect: a rendered test that opens a picture from a design card, clicks the second option's button, clicks the first option's button, with the question file touched (re-read) between clicks, and repeats five times asserting the shown picture changes every time. Also try without the re-read, with the paired mode on, and from the slideshow opened by "View N images". Find the real cause before changing code; if the guess above is wrong, say what it was. A click that cannot be honoured must show why, never nothing.
- Round 1b, mockups only: how one shared Before per change is shown on the card and in the viewer so that switching options always changes the picture (each option opens on its After; Before is shown once, or beside it in Paired). Two treatments, at 658 and 1198, made-up data with visibly different After pictures per option, in the Herdr look. Write `~/dev/utils/docket/builds/docket-u7y/design.html` with images under `design/<option>/<change>/`, plus a separate Before file per option (today's card refuses a reused file). Send `[docket-u7y design] <path>` and wait.
- Round 2 after the pick (do not start): named Before and After fields in the proposal with old records still readable, filing refuses a Before without an After, skill text guidance that both sides of a pair come from the same fixture, state, width and capture path.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 8dc1f5a891573b469f60122a7c6f22e3a9124c68: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- A pick still approves exactly one proposal; existing recorded picks must stay valid and readable.
- No change to stored proposal shape in this round.
- The picture limit per question stays.


## Scope and boundaries
- Allowed this round: `crates/docket-window/src/questions/design*`, `viewer.rs`, their tests; files under the main checkout's `builds/docket-u7y/`.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under 100 lines.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end of round 1a. No ticket label on scratch terminals. Never drive, capture or close the owner's own window; captures use made-up data only. Test data files are `.txt` or Rust, not Markdown outside the document layout.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close.


## Browser checks
Confirm every image path in `design.html` resolves. No preview service.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-u7y devserve up`; otherwise use the launch owner docket-designpics. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-u7y/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- The switch-back defect is reproduced by a failing rendered test, fixed, and the gate exits 0; send `[docket-u7y report] <path>` for that part.
- The design page has been sent.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

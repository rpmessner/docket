# Brief: docket-7vd

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-chooseproj on feat/docket-7vd-choose-project. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-7vd`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-7vd --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-7vd question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-7vd/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-7vd images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-7vd/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-7vd report] ~/dev/utils/docket/builds/docket-7vd/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-7vd: with All projects selected, Decisions shows all five tabs. Your steps, Work approvals and Answered show their counts and, when opened, a short "choose a project" list: one row per project that has items, each switching to that project with the same tab open. The owner picked "Choose a project". Today those three tabs vanish under All projects with no explanation, which is why he could not find Move to Backlog.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-7vd` in the main checkout `~/dev/utils/docket`); `docs/specs/docket.md` section 44.
- The approved pictures in `~/dev/utils/docket-assets/docket-7vd/`: `steps-658/choose.png`, `steps-1198/choose.png`, `approvals-658/choose.png`, `approvals-1198/choose.png`.
- The mockup report `builds/docket-7vd/report.md` in the main checkout: what exists today with file references (`view/panes.rs::decision_items`, `desk.rs::route_scope`, where the counts come from) and what the option does to the counts.


## Tickets
docket-7vd. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` with the headless window tests, first failing on the base: under All projects with three projects (one with steps, approvals and answered items, one with one of each, one with none): all five Decisions tabs exist at 658 and 1198; each of the three shows the count of what its rows add up to and no count when zero; opening one shows the sentence and one row per project that has items for that tab, with the project's letter mark and its numbers ("2 ready · 9 approved", "5 steps"), none for a project with nothing; a row is a button (click, Enter, Space; Tab order top to bottom) that selects that project and lands on the same tab with the same split state; Back/All projects returns; with nothing in any project the pane says so plainly instead of an empty list; the Decisions badge and the bar's counts under All projects equal the sum of what the five tabs can open; routes that open a step or an approval from elsewhere (a wake, a link, `docket ui send`) while All projects is selected land on the owning project's tab instead of nowhere.
- This is a small routing-and-pane change. Do not build combined lists. If the scope/route handling is a state table, extend the table; no parallel flags.
- Spec: replace section 44's "Choose a project for Your steps, Work approvals and Answered" paragraph with what the window now does.
- `verify-before-claiming` and `code-review` (Standards, Spec, Risk) before the report.
- Evidence: for each of the four change names (`steps-658`, `steps-1198`, `approvals-658`, `approvals-1198`), `before.png` (this worktree's base, same fixture and width, All projects → Decisions as it is today) and `after.png`, whole window, offscreen, made-up projects like the mockups', under `builds/docket-7vd/evidence/<change>/` in the main checkout; every file unique, none identical to a mockup, each at most 9,000,000 pixels. Nothing in a picture may overlap or clip. List every difference from the picked mockups in the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 36b32670b27d0f91d8d89bbf427ad718741427bb: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Owner picked "Choose a project" (docket-q-c6493df60decd955) over combined lists.
- What approval, parking and steps do is unchanged. Decisions with one project selected is unchanged.


## Scope and boundaries
- Allowed: `crates/docket-window/src/view/panes.rs`, `desk.rs`, the Decisions tab strip and its counts, a small pane for the project rows, tests and capture fixtures, spec section 44.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- Other branches in flight touch the reader header, step and question card links (pull request 218) and the List rows; stay out of those files.
- This is the owner's working desktop and another build is running. Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=3`, `RUST_TEST_THREADS=4`. If picture-loading tests fail only during the full gate, rerun them alone before concluding anything. No ticket label on scratch terminals. Never drive, capture or close the owner's own window. Never write an owner record to the real store.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send`.
- Before the final captures: merge `origin/feat/docket-dnc.37.3-split-desk` and commit.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-7vd devserve up`; otherwise use the launch owner docket-chooseproj. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-7vd/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-7vd docket-q-c6493df60decd955 b18c9d368f8d08c6a1af5b8edba4cb104cd90e6b0d30163138fef7c84857e97a Choose a project


## Done when
- `scripts/gate.sh` exits 0, the worktree is clean, and the report (Try it, Evidence with the four pairs, differences from the mockups, review, Not verified, commits) is sent as `[docket-7vd report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

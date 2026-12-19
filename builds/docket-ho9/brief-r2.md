# Brief: docket-ho9

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-acton on feat/docket-ho9-act-on-ticket. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-ho9`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-ho9 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-ho9 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-ho9/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-ho9 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-ho9/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-ho9 report] ~/dev/utils/docket/builds/docket-ho9/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-ho9: from anything that names a ticket, the owner reaches the action on it. He picked the set "Menu, numbers on hover, Approved stays below":
1. `reader`: the ticket reader's header shows the approval state and one "Approval" menu button holding the actions that apply (Approve / Approve separately / Remove Go / Move to Backlog), locked with the reason during a build.
2. `numbers`: listings that lack the ticket number reveal it on hover or selection, with a copy control.
3. `approved`: the Approved list stays at the bottom of Work approvals; a one-line summary ("Approved N · show") stays at the top of the pane and jumps to it.
And: a ticket link on a step card opens the ticket reader, not the read-only evidence preview.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-ho9` in the main checkout `~/dev/utils/docket`); `docs/specs/docket.md` on Work approvals, the Approved list and its locks.
- The approved pictures in `~/dev/utils/docket-assets/docket-ho9/`: `reader-658/b.png`, `reader-1198/b.png`, `numbers-658/b.png`, `numbers-1198/b.png`, `approved-658/a.png`, `approved-1198/a.png`.
- The mockup report `builds/docket-ho9/report.md` in the main checkout: its two tables are the inventory (where numbers appear, where approval actions appear, with file references and the conditions of each action). Note what it says: the reader today offers Withdraw approval without the Approved list's build-state guard, receipt or Move to Backlog.


## Tickets
docket-ho9. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` with the headless window tests, one slice per part, committed separately:
  - reader: for an approved, an inherited, an undecided, a parked and a locked ticket, the header shows the state and the Approval menu lists exactly the applicable actions; each action goes through the SAME code path, guards, locks and Undo receipt as the existing control on Work approvals or Backlog (one source of truth for which actions apply: a small table of state -> actions used by the reader menu and the Approved rows, not a copy); the menu opens and closes by click, Escape and keyboard, and is reachable by Tab; closed tickets and documents show no menu. The reader's existing Withdraw approval / Approve buttons are replaced by the menu, not kept beside it.
  - step link: a ticket link on a plain and on a multi-action step opens the reader (narrow: replaces the list with a way back; split: in the ticket pane); evidence links keep opening the preview.
  - numbers: for each listing in the report's table that lacks the number (Board epic tiles and lane headings, Graph epic map tiles and Back to / Needs lines, parent epic names on List, Backlog and Work approvals, question summaries, pull request summaries where the ticket is unambiguous, step history), hovering or selecting shows the number and a copy control that puts the number on the clipboard and confirms it; keyboard selection reveals it too; never guess a number that is absent or ambiguous.
  - approved: the summary line stays visible at the top while the pane scrolls, shows the count, jumps to and opens the Approved list, and is absent when nothing is approved.
- `verify-before-claiming` and `code-review` (Standards, Spec, Risk) before the report.
- Evidence: for each of the six change names (`reader-658`, `reader-1198`, `numbers-658`, `numbers-1198`, `approved-658`, `approved-1198`), `before.png` (this worktree's base, same fixture and width) and `after.png`, offscreen with made-up tickets like the mockups', under `builds/docket-ho9/evidence/<change>/` in the main checkout; every file unique, none identical to a mockup, each at most 9,000,000 pixels. The reader pictures show the menu open; the numbers pictures show a hovered or selected item. List every difference from the picked mockups in the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 508aa15d931425d90383f99c0d89056d6c23cc56: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Owner picked the set above (docket-q-724c37e4c9411e06) against my recommendation of always-visible buttons and numbers; build what he picked.
- Who may approve or park and what the actions do are unchanged, as are the receipts and the locks during a build. The reader gains the same guard and receipt the Approved list has; it does not get a weaker path.
- No new screen and no search-by-number box.
- The other machine's views are read-only: no menu there.


## Scope and boundaries
- Allowed: `crates/docket-window/src/` (drawer, go, steps, evidence routing, board, graph, list, backlog, questions, pulls views as the inventory requires), tests and capture fixtures, the spec paragraphs for the reader and Work approvals.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- Another build is changing `steps.rs` and `steps/rich.rs` (the mark in front of a step becomes a checkbox). Keep your change there to the link's target.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=3`, `RUST_TEST_THREADS=4`. If picture-loading tests fail only during the full gate, rerun them alone before concluding anything. No ticket label on scratch terminals. Never drive, capture or close the owner's own window. Never write an approval, a park or any owner record to the real store.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send`; if a part turns out much larger than the others, tell me before cutting anything.
- Before the final captures: merge `origin/feat/docket-dnc.37.3-split-desk` and commit.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-ho9 devserve up`; otherwise use the launch owner docket-acton. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-ho9/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-ho9 docket-q-724c37e4c9411e06 aa3f7bcba7429149ff83cc391ef3de564c6fc596979892390b02fbd978cbbcd3 Menu, numbers on hover, Approved stays below


## Done when
- `scripts/gate.sh` exits 0, the worktree is clean, and the report (Try it, Evidence with the six pairs, differences from the mockups, review, Not verified, commits) is sent as `[docket-ho9 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

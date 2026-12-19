# Brief: docket-ho9

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-findact-round on design/docket-ho9-find-act. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-ho9`, at most five at a time. No other child sessions.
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
- Write your report to ~/dev/utils/docket/builds/docket-ho9/report.md, not inside this worktree. Then run `hc send t1fx "[docket-ho9 report] ~/dev/utils/docket/builds/docket-ho9/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Design round, mockups only, for docket-ho9: when something names a ticket and asks the owner to act on it, he can get from the name to the action in one step. A Your steps card asked him to move docket-fn8 to Backlog and he could not find how: "i'm having an extremly hard time finding a ui surface that lets me do this, we have like all these different task views and not all of them show you what the ticket number is, and i see no button that says 'move to backlog' on any of them". Nothing from this branch merges.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-ho9` in the main checkout `~/dev/utils/docket`); `docs/specs/docket.md` on Work approvals and the Approved list (decision 37 and the paragraph on Remove Go and Move to Backlog).
- The design round rules in the `dispatch` skill (`launch.md`, Design round; `closeout.md`, step 3) and the `design-pack`, `ui-patterns` and `ux-laws` skills.
- Establish first and put in the report as a table with file references: (1) every place a ticket is listed or named (Board epic cards and ticket cards, List, Graph nodes, Timeline, Backlog, Work approvals waiting cards, the Approved list, stalled and blocked rows, step cards, question cards, pull request cards, the ticket reader's header, the other machine's lists) and whether it shows the ticket number; (2) every place an approval action is offered today (Approve, Approve separately, Withdraw approval or Remove Go, Move to Backlog, Undo) with its conditions and locks, including `go/approved.rs::withdrawal_controls`, the reader's controls in `drawer.rs` and `go.rs::wording`, and the Backlog view; (3) what clicking the ticket link on a step card opens today.


## Tickets
docket-ho9. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- No product tests in a design round. Prefer honest captures from a throwaway prototype over static drawings; say which you used.
- The round answers three things; show each as its own change, each with two options, each at 658 and 1198, made-up tickets with realistic titles:
  1. `reader`: the ticket reader's header. (A) the approval actions that apply to this ticket shown in the header as buttons with the state beside them ("Approved · Remove Go · Move to Backlog", "Not decided · Approve · Move to Backlog", locked with the reason during a build, "Approved through epic X" when inherited); (B) one "Approval" menu button in the header that opens those actions. Show an approved ticket, an inherited one, an undecided one and a locked one.
  2. `numbers`: the listings from your inventory that lack the ticket number. (A) the number as a muted prefix or suffix on the existing line; (B) the number only on hover/selection plus a "copy number" affordance. Show the Board cards and any other listing that lacks it, with long titles.
  3. `approved`: where the Approved list lives on Work approvals. (A) stays at the bottom but a sticky one-line summary ("Approved 23 · show") is always visible at the top of the pane and jumps to it; (B) Approved moves above the waiting cards, collapsed to its one line by default.
- Also show, in the `reader` pictures, the step card whose ticket link leads there, so the path from the card to the action is visible in one picture.
- Colour carries information; every colour from the theme; bundled Lucide icons only. Buttons must read as buttons at rest.
- One PNG per picture under this worktree's `.pi/design/docket-ho9/<change>/<file>.png`: change folders `reader-658`, `reader-1198`, `numbers-658`, `numbers-1198`, `approved-658`, `approved-1198`, files `a.png` and `b.png` in each; 12 pictures, each unique.
- Send `[docket-ho9 images]` with the option names, change names and file list, and wait for the pinned commit from me before writing the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against b6527d180fd1ad76ffb6688e7f2aba1f57caf905: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Who may approve or park (the owner, in the window) and what the actions do are unchanged, as are the Undo receipts and the locks during a build.
- No new screen and no search-by-number box in this round: the reader is the place to act. If your inventory shows the reader cannot be reached from some listing, say so.


## Scope and boundaries
- Allowed: prototype edits under `crates/docket-window/src/` and capture fixtures, and `.pi/design/`. Throwaway: nothing here is published.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=3`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window; captures are offscreen with made-up data only. Never write an approval, a park or any owner record to the real store.
- Do not create, copy or edit ticket files, and do not copy the ticket into this worktree. No push, no pull request, no ticket close.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-ho9 devserve up`; otherwise use the launch owner docket-findact-round. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-ho9/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
Design round: mockups only


## Done when
- The images are sent, I have returned the pinned commit, and the report has the two inventory tables, each option, each change and one `Image: URL` line per picture.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

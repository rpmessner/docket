# Brief: docket-4kb.15

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-footerdirect on feat/docket-4kb.15-footer-direct. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-4kb.15`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-4kb.15 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-4kb.15 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-4kb.15/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-4kb.15 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-4kb.15/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-4kb.15 report] ~/dev/utils/docket/builds/docket-4kb.15/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build the owner's pick, **Direct**, for the footer: the coordinator's name with its main action as a visible kit button beside it (Focus, or Start when there is none); builds as "N running" next to a "Build limit: N" menu; a red "N stalled" chip only when something is stalled; amber only for what the owner can change; everything on one line in the footer's one panel.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-4kb.15` in the main checkout `~/dev/utils/docket`); the round's report `builds/docket-4kb.15/report.md` (what the prototype did and found; the prototype branch is gone, build it properly).
- The footer code in every state (no coordinator, running, ended with resume, send again, Herdr unavailable, build limit unset, limit reached, stalled, All projects); `kit.rs`; the picked pictures `~/dev/utils/docket-assets/docket-4kb.15/footer-{658,1198}-{well,attention,none}/direct.png`.
- The dispatch skill's `closeout.md` on design builds (evidence folders, captures).


## Tickets
docket-4kb.15. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Every footer state, not only the three pictured, tests first: each existing action (focus, start, resume, send again, Clear, the limit's global and per-project steppers) is still reachable and does what it did; the stalled chip opens what the stalled count opened before; messages such as "Approved work waits for Herdr" keep their meaning.
- Colour carries information: red only for stalled or a failure, amber for a state the owner can change (limit unset, Herdr offline), quiet otherwise; assert the colour per state.
- One line at the minimum window width and at 658: the longest message ends in an ellipsis with a tooltip; nothing wraps or leaves the panel.
- The build limit menu uses the kit menu; keyboard reaches every control in order.
- Evidence for the pull request: whole-window offscreen captures before and after, same made-up data, one folder per change in `builds/docket-4kb.15/evidence/<change>/{before,after}.png` (main checkout), change names exactly: `footer-658-well`, `footer-658-attention`, `footer-658-none`, `footer-1198-well`, `footer-1198-attention`, `footer-1198-none`. Compare your after pictures with the picked ones and list every visible difference in the report.
- A measuring test at the narrowest pane, 658 and 1198 with 160-character titles and the longest ticket number (`docket-dnc.37.17`): no text crosses its row or container, enters a neighbouring column, or is cut without an ellipsis in its own cell.
- Run `ux-critique` on the captures; `verify-before-claiming`; `code-review` (Standards, Spec, Risk).

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 2fd6f308348f421de606d9f0131b70f93299d91e: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Option picked: Direct (docket-q-adf51b5dc284c5fa), against my recommendation of Status bar.
- Six evidence folders, one per state and width, each with before/after; the before for the attention and none states is the unmodified base in that same state.
- What the footer reports and what each action does are unchanged.
- Use the Rail kit (`crates/docket-window/src/kit.rs`, merged) for any control you touch.
- If the picked picture and a rule in core disagree, stop and ask me.


## Scope and boundaries
- Allowed: the footer in `crates/docket-window/src/`, their tests.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This is the owner's working desktop and several other builds are running. Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=2`, `RUST_TEST_THREADS=2`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window; captures are offscreen with made-up data only.
- Running now: the reader (docket-4kb.11), approval buttons (docket-4kb.13), Graph controls (docket-4kb.3), viewers (docket-4kb.18), question cards (docket-4kb.16), right-click menus (docket-4kb.20: adds `kit::menu_panel` and `kit::menu_row`; shape your limit menu so it can use them), the top bar (docket-4kb.14), the hide-Decisions icon (docket-4kb.2). You own the footer. Tell me before touching `kit.rs` beyond what this brief names.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-4kb.15 devserve up`; otherwise use the launch owner docket-footerdirect. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-4kb.15/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-4kb.15 docket-q-adf51b5dc284c5fa 21f7e24dc7b0fe876b0e6a052db9f20db223c30e997458d11a60239bc8a717b5 Direct


## Done when
- `scripts/gate.sh` exits 0 after merging `origin/feat/docket-dnc.37.3-split-desk`, the worktree is clean and committed, evidence is in place, and the report (what changed, differences from the pick, review, Not verified, a Try it for the owner) is sent as `[docket-4kb.15 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

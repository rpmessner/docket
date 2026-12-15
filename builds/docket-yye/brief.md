# Brief: docket-yye

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-contextmenus on feat/docket-yye-context-menus. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-yye --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-yye question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. Do not build it.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-yye/report.md, not inside this worktree. Then run `hc send t1fx "[docket-yye report] /home/rpmessner/dev/utils/docket/builds/docket-yye/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
A design pass for right-click menus in docket's window: which things get a menu, what is in each, and how the menu looks and behaves. This round ends with rendered options for the owner to pick from and the non-visible groundwork. The visible menus are built only after his pick.


## Read first
- `AGENTS.md`; `tickets/docket-yye.md` in this worktree (the owner's words, candidate targets, rules, and his decision: docket's own overlay, no widget library).
- Herdr's own menu, read only, as the model: `~/.config/herdr-app/mods/menu/main.js` (pointer overlay of flex rows, 31 px height, 7 px radius, 14 px icons, shortcut labels on the right), and `~/.config/herdr-app/AGENTS.md` (search: menu, right-click).
- The look the owner chose: `builds/docket-jei/herdr-match.md` and option C in `builds/docket-jei/design.html` in the main checkout `/home/rpmessner/dev/utils/docket` ("Herdr look": Herdr's shapes and icons, colours from Omarchy). docket-jei is building it in `../docket-colours`; do not depend on its unmerged code.
- `builds/docket-bak/findings.md` in the main checkout: what a context menu costs (focus, overlays, dismissal, action routing) and the spike's right-click render.
- docket's window: how pointer input and overlays work today (`rg -n 'MouseButton|on_mouse_down|deferred|anchored|overlay' crates/docket-window/src | head -40`), the picker (`crates/docket-window/src/view/picker.rs`) as the existing overlay with keys and dismissal, and every action a menu might offer: ticket cards and rows (`board`, `list`), pull request cards (`pulls/view.rs`: open on GitHub, send back, view screenshots; Approve stays a button, see below), question cards, steps, tabs and the project and machine chips, selected text (`prose.rs`, selection and copy).
- Skills: `design-pack`, `ux-laws`, `ui-patterns`, `ux-critique`, `tdd`.


## Tickets
docket-yye. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Not visible, build now with `tdd`: the menu as a state machine declared as a table (house rule: state machine skeleton, `docket-fsm`): closed, open at a target with a highlighted item, events open / move / activate / dismiss (outside press, Escape, scroll, focus loss, target disappearing on reload), effects as data. And a pure function from a target (ticket, pull request, question, step, tab, selection) and its state to the list of menu items, each mapped to an existing action. No new behaviours: a menu item only invokes something the window can already do.
- Visible, after the pick: rendered input tests with real right-button presses and keyboard.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 00fe07caac52172bc8091f0d4cc8638d4731b88c: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Own overlay modelled on Herdr's menu; no new dependency.
- Every menu action also exists as a visible control or key; a menu never becomes the only way to do something.
- Approve for a pull request and for work, and anything that answers as the owner, is NOT offered in a menu: those stay deliberate buttons. Destructive or owner-only actions that are offered keep their existing confirm.
- The keyboard can open the menu for the focused or selected item, move in it and dismiss it.
- A menu shows only actions valid for that item's current state; unavailable actions are omitted or shown disabled with the reason. Propose which, consistently.
- Design pass deliverable: an inventory table (target, items, the existing action each maps to, key) and renders at 658 and 1198 wide with made-up data of the menu open on: a board card, a list row, a pull request card, a question card, a step with commands, a tab or chip, and selected text; plus edge cases (near the window's right and bottom edges, a long item label, a disabled item). Two variants where there is a real choice (for example with icons and shortcut labels versus text only; grouped with separators versus flat). Write `/home/rpmessner/dev/utils/docket/builds/docket-yye/design.html` with images in `design/` beside it (side by side, labelled, relative paths, no network scripts, short recommendation at top). Send `[docket-yye design] <path>` and wait for the relay. A render-only spike is fine.


## Scope and boundaries
- Allowed this round: a new menu module under `crates/docket-window/src/` with its state table, item mapping and tests; a render-only spike; the page.
- Other builds are restyling or changing nearby files: docket-jei (whole window look), docket-oa6 (Your steps card), docket-kln (design question card), docket-of9 (pulls approval path). Keep this round's committed code in its own module and list anything it will later need to touch.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under 100 lines.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window or Herdr's.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close.


## Browser checks
Confirm every image path in `design.html` resolves. No preview service.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-yye devserve up`; otherwise use the launch owner docket-contextmenus. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-yye/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- The page and inventory exist and the coordinator has the path.
- The state table and item mapping are committed with tests, unwired; the gate exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

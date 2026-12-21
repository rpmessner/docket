# Brief: docket-bak

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-herdrkit on spike/docket-bak-herdr-kit. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-bak --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-bak question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. Do not build it.
- Write your report to ~/dev/utils/docket/builds/docket-bak/report.md, not inside this worktree. Then run `hc send t1fx "[docket-bak report] ~/dev/utils/docket/builds/docket-bak/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Find out whether docket's window can be built on the component library Herdr uses, and show it: verified facts from primary sources, one docket screen rendered with the kit beside the current one, and a recommendation the owner can answer as one question (adopt the kit, copy specific widgets, or keep docket's own widgets styled to match). Nothing in this round changes the installed window.


## Read first
- `AGENTS.md`; `tickets/docket-bak.md` in this worktree (what the coordinator found and what is unchecked).
- Herdr's side, read only: `~/.config/herdr-app/gpui-kit.d.ts` and `herdr.d.ts` (the kit surface Herdr's mods use and the runtime version it names), `~/.config/herdr-app/mods/menu/main.js` and `mods/sheet-tabs`, `mods/agents` (how Herdr's menu, tabs and rows are composed), `~/.config/herdr-app/AGENTS.md` (search: menu, theme, icon).
- `builds/docket-jei/herdr-match.md` in the main checkout `~/dev/utils/docket` if present: the measured reference for Herdr's look.
- The crates: `gpui-base`, `gpui-component`, `gpui-kit`, `gpui-kit-assets` on crates.io and their repository (named in `cargo info`). Read source from the registry after `cargo fetch` in a scratch project, not from memory.
- docket's side: `crates/docket-window/src/pulls/view.rs`, `view/` (tabs, picker), `theme.rs`, `crates/docket-platform/Cargo.toml`, `deny.toml` (licence and duplicate policy), the offscreen capture harness (`rg -n 'DOCKET_.*_SHOTS' crates/docket-window/src | head`).
- Skills: `research`, `prototype`.


## Tickets
docket-bak. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
None: research and a throwaway spike. `verify-before-claiming` for every fact in the findings: cite the file and line or the command output.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 3bbaae8da83b1e88b735d56c8f210853e1b0a8bd: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Answer from primary sources: which crates and versions Herdr's installed build uses and whether they are the published ones or a fork; licences of every crate the kit would add (full `cargo tree` and `cargo deny check` result in a scratch copy); what `gpui-fast` and `gpui-pre-macros` are and whether they replace or sit beside `gpui` 0.3; added compile time and binary size (measure, niced); whether the kit works with docket's offscreen test harness on Linux and with the macOS platform crates docket uses; whether its theme can be fed from the Omarchy palette docket already reads; which widgets it has that docket needs (button, badge, tabs, menu and context menu, tooltip, icon set, list rows, scroll, text input).
- Spike in a scratch crate or behind a throwaway branch commit (message says "spike"): the pull request card and a right-click context menu on it, built with the kit, rendered offscreen at 658 and 1198 with made-up data, beside the current card. The spike may add dependencies in this worktree only; it is never merged.
- Write `~/dev/utils/docket/builds/docket-bak/findings.md` (facts with sources, measurements, risks, recommendation, what adoption would cost slice by slice) and `~/dev/utils/docket/builds/docket-bak/design.html` with images in `design/` beside it (current vs kit, labelled, relative paths, no network scripts). Send `[docket-bak design] <path>` when both exist.
- If the published kit cannot build against docket's GPUI, stop the spike, say exactly why, and give the next best option.


## Scope and boundaries
- No change to tracked Cargo files, `deny.toml` or any protected file is to be kept: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Spike edits to Cargo files stay in a spike commit and are called out in the report.
- Network: crates.io and the kit's public repository only. Send nothing about this project or its owner to any service.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window or Herdr's.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close.


## Browser checks
Confirm every image path in `design.html` resolves. No preview service.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-bak devserve up`; otherwise use the launch owner docket-herdrkit. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-bak/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- Every unchecked point in the ticket has an answer with a source, or "could not determine" with what was tried.
- The findings, the page and the recommendation exist and the coordinator has the path.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

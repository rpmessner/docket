# Brief: docket-jei

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-colours on fix/docket-jei-colours-back. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-jei --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-jei question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-jei/report.md, not inside this worktree. Then run `hc send t1fx "[docket-jei report] /home/rpmessner/dev/utils/docket/builds/docket-jei/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Give the window its colours back so that colour carries information again, with each colour still meaning one thing. Two phases, and phase 2 does not start until the owner has picked from phase 1.


## Read first
- `AGENTS.md`; `tickets/docket-jei.md` in this worktree, including the notes: they carry the owner's words. Summary of them: he did not approve the removal, "making one color do one thing doesn't mean getting rid of all the colors; now it's monochromatic and boring and I get less information".
- What changed: `git show da5cd01` (docket-av0, removed colour from 28 files) and `git show 45457c2` plus the rest of `git log --oneline ea9ef12..HEAD -- crates/docket-window/src/theme.rs` (docket-2cn, greyer secondary text, titles no longer blue). `ea9ef12` is the last build he liked the colours of.
- `crates/docket-window/src/theme.rs`, the colour table in `docs/specs/docket.md`, and the offscreen capture harness the earlier builds used (`rg -n 'DOCKET_.*_SHOTS' crates/docket-window/src`).
- Skills: `design-pack`, `ux-critique`, `ui-patterns`.


## Tickets
docket-jei. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the rendered-test seam: for each restored use, a test that the element is drawn in its colour role.
- Colour roles stay data: one table in `theme.rs` (role to meaning), the spec table generated from or checked against it by a test, so the two cannot drift.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 747a92354c80a3a4f39d05d542bff2e43dc9ca21: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
Two phases. Phase 2 does not start until the owner has picked from phase 1. Phase 1 is a design pass: no pull request, nothing merged.
1. Capture the same screens, same made-up data, at 658 and 1198 wide, from three trees: `ea9ef12` (before), the current tip (now), and each option you propose. Screens: Board, Work approvals, Pull requests (with failing, conflicts, sent back, approved), Timeline, a question card with a recommendation, a ticket reader with a diff, an error notice. Use a second worktree or `git stash`-free checkouts for the older trees; do not disturb this branch.
2. Propose two or three options, as real renders, not drawings. At least: (A) every colour use exactly as at ea9ef12, keeping only the non-colour changes; (B) colours back wherever they carry information (states, warnings, errors, approved, recommendation, legend, diff), with a written table where each colour has one meaning and no meaning is left colourless; optionally (C) if you see a better one. Say for each what information a glance gives that the current build does not.
3. The quieter secondary text and plain (not blue) titles from docket-2cn are a separate choice: show with and without.
4. Write one self-contained HTML page, `builds/docket-jei/design.html` in the MAIN checkout path the coordinator gives you below, with the images beside it in `builds/docket-jei/design/`. Side by side, labelled, the same screen in a row across before / now / A / B. Relative image paths. Made-up data only. No scripts from the network.
5. Stop and send the coordinator `[docket-jei design] <path to design.html>`. The coordinator presents it to the owner as a question. Wait for the relay.

Main checkout path for the page: `/home/rpmessner/dev/utils/docket/builds/docket-jei/` (writing these evidence files there is allowed; nothing else in the main checkout).

Phase 2, after the owner's pick, builds only what he picked:
- Keep what was not about colour: one needs-you number per project with the breakdown inside, the tabs fitting, titles opening tickets, the Work approvals wording.


## Scope and boundaries
- Allowed: `crates/docket-window/src/`, its tests, `docs/specs/docket.md`, `README.md` where it describes colours.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under the lint limit of 100 lines.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window. Captures are offscreen with made-up data.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close: the coordinator does those.
- Merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate.


## Browser checks
Open `design.html` once in a headless check or by reading it back to confirm every image path resolves. No preview service.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-jei devserve up`; otherwise use the launch owner docket-colours. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-jei/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- Phase 1: the page exists, every image loads, and the coordinator has the path.
- Phase 2 (after the owner's pick): every colour use changed by da5cd01 is accounted for in the report (restored, or changed with the reason the owner picked); before / now / after captures in the report folder; `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

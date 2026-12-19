# Brief: docket-vfg

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t2j6. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/spinningglyph on feat/docket-vfg-spinning-glyph. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `pi --model anthropic/claude-haiku-5-5 --tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-vfg`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working. Use the Done when command for the final gates.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-vfg --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t2j6 "[docket-vfg question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views at ~/dev/utils/docket/builds/docket-vfg/evidence/design-pack.md (and any extra views under ~/dev/utils/docket/builds/docket-vfg/evidence/) and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t2j6 "[docket-vfg images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-vfg/report-r4.md, not inside this worktree. Then run `hc send t2j6 "[docket-vfg report] ~/dev/utils/docket/builds/docket-vfg/report-r4.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Do docket-vfg: the Building glyph (the yellow half circle) spins in place wherever docket shows a building ticket, like Herdr's working indicator: Graph nodes, Board cards, List and Timeline rows, and the All projects badges. With reduced motion on it stays still, as BusyEdge already does.


## This round
Your root cause shows the Board was never broken in a real window. The test window just doesn't run gpui's frame loop. So round 3's fix trades a correct, cheap mechanism for a costlier one: it redraws the containing view at 8 fps, and it turns in ten steps instead of smoothly. Don't break what works:

1. Revert `d054d3a2` and `21a79e0c`: return to `with_timed_transformation` plus `with_max_fps(8)`, as of `18d53f96`. Keep `f819187c` only if something still uses it; otherwise revert it too.
   - Drop the window frame tests that can't pass without a frame loop.
   - Keep the box-stability and reduced-motion tests.
2. Verify in a real frame loop instead. Run `docket ui` against a scratch repo with made-up data in your own headless sway (own XDG dirs; never the owner's desktop or Herdr). Its output is visible, so gpui's frame loop runs.
   - Take grim bursts of the Board, List, Graph and All projects.
   - Show that each Building glyph turns between frames and that reduced motion stops it.
   - Find a sanctioned way to open the scratch repo, such as running `docket ui` with cwd inside the scratch repo, or a config file in your scratch XDG config dir written with your shell. If the only way is an owner-guarded command, stop and tell me. Don't route around the guard.
3. Measure idle CPU in that same headless window: 10 Building glyphs spinning, against reduced motion, 60 s each, from `/proc/<pid>/stat` or `pidstat`. Give the numbers.
4. Pause when hidden or off screen: report what gpui does with timed transformations when the window isn't visible (Wayland frame callbacks stop) and when the glyph is scrolled out of view. Measure it if you can. Don't build anything new for it this round.
5. Retake the captures from the real headless window, using grim crops or whole-window shots, at 0, 200, 400 and 600 ms plus reduced motion. Update `manifest.json` with Captured: <tip> <head>.
6. Locked gate, then report. Stop everything you started.

## Read first
- `AGENTS.md`; `docket show docket-vfg` in the main checkout `~/dev/utils/docket` (the owner's words are under Visual change).
- The shared status glyph in `crates/docket-window` (kit / theme status icons), `BusyEdge` and how it honours reduced motion, and gpui's `with_animation` with rotation transforms.


## Tickets
docket-vfg. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the window seam: a window test with a building ticket shows the glyph animating, and with reduced motion on shows it still. Its bounds never change while it turns (docket-s8y's rule: no reflow).
- `animation-performance`: one shared animation clock, paused when the window is hidden or the glyph is off screen. Measure idle CPU with 10 spinning glyphs against the same view static, and report both numbers.
- `ux-critique` on before and after captures; `code-review`, `verify-before-claiming`.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 1798934fc429dfdc7c1bf92f691fa72581ab32ff: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings before the final gate.

## Decisions already made
- Only the Building glyph moves. Ready, Blocked and Done glyphs, and every glyph's colour and size, stay the same.
- Speed close to Herdr's working indicator: measure Herdr's rotation period, or ask me, rather than guess.
- Real input in E2E runs only on a headless sway with its own XDG dirs, never on the shared desktop.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-vfg devserve up`; otherwise use the launch owner spinningglyph. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-vfg/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
Specified: the owner described the look
> it'd be nice if these semi-circle icons spun like the herdr ones do

## Done when
- Final gate under the shared lock, run from the main checkout: `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-vfg --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-vfg report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-vfg --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/spinningglyph. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

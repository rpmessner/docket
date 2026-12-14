# Brief: docket-dnc.37.9 — Epic map: cross-epic blockers named and linked

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-xepic on feat/docket-dnc.37.9-cross-epic-links. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.37.9 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.9/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.37.9 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.9/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: c6b56b38869027e364d5f0f9734f8bdcc08b631d (feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never drive or capture Ryan's own window; never read or write his real config or data folders. Scratch repos with separate XDG config, data and runtime folders at literal paths.
- One commit per shell command where lint configuration differs; plain add-then-commit lines are fine. Stage a conflict resolution in its own command, then a plain `git commit` in the next.
- A safety hook refuses owner actions unless the target is plainly a scratch git repository outside the owner's config. No shell variables or command substitution in paths. For any PTY probe set SHELL=/bin/sh.
- The same hook refuses a shell script that writes a file when it cannot tell the destination. Write files with your file tool, or one literal destination per command.
- The ticket file in this worktree is already the right version. Do not copy ticket files from anywhere else.
- Run the gate as `RUST_TEST_THREADS=4 scripts/gate.sh` with nothing else set. Tests must not read the real user config.
- Save captures under /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.9/evidence/, not under target/.

## Goal
On the epic map, an epic whose work waits on another epic says which one, and the owner can follow that to the blocking epic and come back. The ticket is the scope.

## Read first, before designing
AGENTS.md; the ticket; docs/specs/docket.md decisions 40 and 41; README.md on the Graph; `crates/docket-core/src/graph/summary.rs` (`EpicGroup`, `Summary`, `Epic::summary` and its scan for outside blockers); `crates/docket-window/src/graph/map.rs` (`Overview`, tiles, Map and Focus transitions and their test table); /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.8/report.md, report-r2.md and report-r3.md. Since docket-sjo a ticket can also be blocked by a ticket in another repo: read how that is represented and include it.

## Decisions already made
- The summary gains the list of unresolved outside blockers per epic, as data in docket-core: for each, the blocking ticket, its epic (or "no epic"), its repo when it is another repo, and whether it is resolved. One pure function with a test table; no second scan in view code.
- Tile: a Cross-blocked tile shows "Needs <epic name>" for the first unresolved blocker, as a link. With more than one, "Needs <epic name> +N" where +N opens the full list in place (no duplicated tiles, no floating card: it expands within the tile or the pane layout). A blocker in another repo reads "Needs <repo> · <epic or ticket>" and is not a link to a tile; say what clicking it does (recommendation: nothing clickable, the owner switches project himself; no cross-repo navigation here).
- Following a link: focuses the blocking epic if the current filter hides it, otherwise scrolls to and highlights its tile; say which rule you chose and keep one. Returning (Escape or Epic map, or a "Back to <epic>" control you add) lands on the same tile with the same filter and scroll. Add the link-follow and return to the Map and Focus state table as data and to its test table.
- In focus: the epic's outside blockers appear above its local chain, each naming ticket and epic, linked the same way.
- An Active epic that also has outside blockers stays Active (decision 41's precedence) but still shows the Needs line. Say how it reads.
- Selection and links must not look like actions: no filled accent on a chip, link or selected tile.
- `ui state` reports the blockers per epic; `ui send` can follow a link and return. Additive only.
- Sibling builds are changing the window now: the Board is getting the same map (docket-dnc.37.10, which reuses `EpicGroup` and `Summary` and may extract the tile layout from map.rs), a project picker replaces the repo buttons, and coordinator roles change the top bar and status line. Keep your change inside the graph modules and the summary; expect a merge in map.rs.
- Protected, do not change: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml, crates/docket-platform/tests/boundary.rs. Functions stay under the lint's 100 lines: split, never allow.
- Theme colours only; product text says owner. Spec decision (use number 45; the coordinator renumbers at integration) and README.

## Skills
principles (state-machine-skeleton); tdd for the blocker list and the link transitions; ui-patterns; ux-critique on captures; verify-before-claiming; code-review against the base: Standards, Spec.

## Done when
Every acceptance box holds with evidence; rendered tests with real clicks and keys cover: one blocker, several blockers and the list, a blocker in another repo, follow and return under each filter, the focused view, narrow mode; captures with made-up data at 658 and 1198, before and after; the gate exits 0.

## Report back
At the standing-rules report path (later rounds report-r2.md and so on): the data shape, the state table change, the rules chosen where this brief says "say", captures, tests, commit SHAs, gate tail, critique findings, a Try it block. Then send the path.

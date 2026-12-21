# Brief: docket-xg4.40

## This build
- Ticket: docket-xg4.40
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-xg4.40-revision-dot on fix/docket-xg4.40-revision-dot
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-xg4.40-revision-dot
- Base: 87e8c8a9b6f5daa20a41e661927cf232ca594e51
- Report: ~/dev/utils/docket/builds/docket-xg4.40/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
With a revision mismatch and at least one remote machine listed, the 8px revision-mismatch dot is drawn whole at the Local tab's top-right corner, above the tab, and clicking it still opens the revision card. With no remote machines nothing changes. This is the owner's pick "Dot over Local" (docket-q-6ea17846fd9293da).


## Read first
- `AGENTS.md`; `docket show docket-xg4.40` in `~/dev/utils/docket`. It names the cause: `revision_marker` is positioned absolute, right 9px, on the group `local_machine` returns (`crates/docket-window/src/machines/view.rs`, around line 257), and `machine_bar` appends the remote tabs to that same group, so the anchor moves to the last remote tab and the tabs paint over it.
- `docket question show docket-q-6ea17846fd9293da --json` for the approved pictures (before and after, dark and light, tabs crop and full-window context).
- `~/dev/utils/docket/builds/docket-xg4.40/evidence/prototype-fix.patch`: the mockup round's 10-line prototype in `view.rs`. It is a starting point, not reviewed code: read it, don't apply it blind.


## Tickets
docket-xg4.40

## Skills
- `tdd` where a seam exists: a test that fails today and pins the dot's anchor to the Local tab when remote tabs are present (layout or element-tree level, whatever the machines view tests already use). If no such seam exists, say so in the report and rely on the captures.
- `verify-before-claiming`.


## Decisions already made
- The look is settled by the owner's pick; build exactly "Dot over Local". Anything that would look different from the approved pictures: stop and ask me with hc send.
- Evidence is native window captures in private headless Sway with made-up data, never the owner's real window: before at the integration tip and after at your final head, for the four approved change keys (`dark-tabs`, `light-tabs`, `dark-context`, `light-context`), 1198 wide dark and 658 wide light, with a revision mismatch and two remote machines. Also capture the no-remote-machines case to show it is unchanged. Write `builds/docket-xg4.40/evidence/manifest.json` in the main checkout with one Before/After row per change key, as recent visual builds did (see `builds/docket-5de/evidence/manifest.json`). Earlier files in that evidence folder are from the mockup round; use new file names.
- Merge the integration tip once before the final capture and gate.


## Scope and boundaries
- Only the machines view (`crates/docket-window/src/machines/`) and its tests. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.
- A scratch window opens silently on Hyprland workspace 15 or in headless Sway and is closed before the report. Never open, capture or drive the owner's window.
- No sibling docket build is running now. Others may start on the footer and Pull requests screen; none touches the machines view.


## Browser checks
None.


## Design
docket-xg4.40 docket-q-6ea17846fd9293da eba3a0500a3dbc3397db4d1e96b4c0e9a8f9763191b7191efbddc98bfa07e534 Dot over Local


## Done when
- The dot is whole at the Local tab's top-right corner with remote machines listed, in dark and light; clicking it opens the revision card; the no-remote case is pixel-identical to before.
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.40 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`. If the gate fails only on the pull-observation lock flake (docket-p9m.19.8), rerun it once.
- Report sent as `[docket-xg4.40 report] PATH`, with a `Visual change:` line in its Summary and a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.40 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-xg4.40-revision-dot. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

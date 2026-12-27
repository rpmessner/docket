# Brief: docket-n0r.5

## This build
- Ticket: docket-n0r.5
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.5-settings-build on feat/docket-n0r.5-settings-screen
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.5-settings-build
- Base: b5ff03021482e96b665b3a695fdb2765091e33ba
- Report: ~/dev/utils/docket/builds/docket-n0r.5/report-r3.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
docket-n0r.5: build the project settings screen as drawn in design round 1, and the redesigned Projects menu the owner picked in round 2 (option B: two lines per project, icons on hover). The settings screen opens from the menu's gear icon.


## Read first
- `AGENTS.md`; `docket show docket-n0r.5` and `docket show docket-n0r` in `~/dev/utils/docket`.
- Spec `docs/specs/project-settings.md` (decisions 1, 5, 16, 31, 43, 47, 51-55; decision 53 has the states' words) and design pack `builds/docket-n0r.5/evidence/design-pack.md` (round 2; keeps round 1's settings-screen views).
- Settings screen, round 1: `builds/docket-n0r.5/report.md` and its `Image:` lines (pinned at c834963c): everyday, unsaved, preview, failed at 1600; everyday and unsaved at 800 dark; short window. The owner said "the settings pages themselves are great": build them as drawn. Prototype: local branch `archive/design/docket-n0r.5-settings-screen` (dee2338d). Read it, don't merge it.
- Projects menu, round 2: `builds/docket-n0r.5/report-r2.md` and its `Image:` lines (pinned at e243d29d): the `b-` pictures for menu-open, menu-hover, menu-drag, menu-parked. Prototype: local branch `archive/design/docket-n0r.5-projects-menu` (c556e0aa). Read it, don't merge it.
- `docket question show docket-q-8f759ba1e7de5367` (picked B) and `docket-q-7135f5196a536c46` (the owner's round 1 answer, word for word).
- Today's Projects menu and window code in `crates/docket-window/src/view/`, `theme.rs`; the settings seam from docket-n0r.3 (`docket settings show --json`, the follows marker) and docket-n0r.4 (settings-started Go).


## Tickets
docket-n0r.5

## Skills
- `tdd` at the window's view-model seams: the settings screen's states (loading, new project, everyday, unsaved, preview, saving failed, saved on this machine only) and their transitions as a `docket_fsm::machine!` table, per the ticket's state diagram; the menu's browse/drag/saving/failed states as a table too.
- Tests: discard returns to viewing; preview then save writes settings; saving fails and keeps edits; stricter vs looser preview wording; the first "What will happen" example stays visible in a short window; drag reorder writes the same order the arrows did; park, pin and bring back act as today; a settings-started ticket never reads as the owner's Go.
- Every control works by keyboard (the ticket's checklist): reorder by keyboard too, since the arrows go.
- `verify-before-claiming`, `code-review`, `ux-critique` on the captures.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Menu, option B: two lines per project, the second "Starts from <template> · N changed"; gear, pin and park icons and the drag grip show on the row under the pointer (and on the keyboard-focused row); a pinned project keeps a filled pin mark; parked projects are dim two-line rows under PARKED with a Bring back icon on hover. Tooltips on every icon ("Project settings", "Pin <name>"/"Unpin <name>", "Park <name>", "Bring back <name>"). One control does one thing.
- The production/prototype type dropdown leaves the menu (the owner's round 1 answer; this overrides the ticket's "the type button stays"). A project's type is its template: "Starts from" shows it, and the settings screen is where it changes, for every project, following settings or not. If that can't be done without a spec change, ask the coordinator before building around it.
- The ↑ ↓ reorder buttons go; drag the grip, or a keyboard shortcut, reorders.
- No real project switches to following settings here; that comes with docket-n0r.10.
- A settings-started ticket shows as a placeholder and must never read as the owner's Go (note on the ticket from n0r.4).
- No tab bars. Tight crops.


## Scope and boundaries
- In: `crates/docket-window` (Projects menu, the new settings screen) and the settings reads and writes it needs in `docket-core`. Out: what settings decide at merge or Go time (n0r.3, n0r.4, n0r.11, done), sync status (docket-n0r.9), moving projects over (n0r.10).
- Stay in this worktree and branch; never push. `git fetch` can fail from builds; use cached `origin/main`.
- Capture in a private headless Sway with made-up projects, never the owner's real window. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. A before build goes under `/var/tmp/<build name>/`.
- Running siblings: docket-ivk (publish's change-document filter in docket-core), docket-std (a research note).


## Browser checks
None.


## Design
docket-n0r.5 docket-q-8f759ba1e7de5367 a5b97d7cd213f1a91831aa9e7db25a8e6e49eea7da81f7950114cedca4d54072 B: two lines, icons on hover


## Done when
- The tests above pass and every checklist item on the ticket holds.
- Captures before (cached `origin/main` build) and after, same size, theme and data, for the four picked changes `docket-n0r.5/menu-open`, `menu-hover`, `menu-drag`, `menu-parked`, cropped tightly to the menu like the mockups. Put the settings screen states (everyday, unsaved, preview, failed at 1600 light; everyday and unsaved at 800 dark; short window) as `extra` pictures. Unique basenames. Write `builds/docket-n0r.5/evidence/manifest.json`. Compare each capture to its mockup and list every difference in the report.
- Final gates, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.5 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with what changed, test names, captures list, `Captured: <base> <head>`, a `## Try it` block and `## Review notes`. Send `[docket-n0r.5 report] PATH` to the coordinator.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n0r.5 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-n0r.5-settings-build. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

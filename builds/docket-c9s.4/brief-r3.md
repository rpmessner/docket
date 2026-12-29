# Brief: docket-c9s.4

## This build
- Ticket: docket-c9s.4
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-c9s.4-open-build-build on feat/docket-c9s.4-open-build
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-c9s.4-open-build-build
- Base: f8e364126ac4675e58befc9342632ba623d49a88
- Report: ~/dev/utils/docket/builds/docket-c9s.4/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
A ticket card whose ticket is being built has a control that opens its build session in Herdr. This is the owner's pick, **Card shortcut**:
- A trailing terminal icon on Board, Work approvals and readable Graph cards opens that ticket's build.
- A known remote build reads "Runs on <machine>".
- No control shows when there's no build or Herdr is absent.
- A press on a build that has since ended replaces the control with "This build ended." on the same card.
- The ticket reader is unchanged.


## This round
Recapture only. Your accepted build is reviewed. Publish refuses its pictures because main has moved, and main's code changes can change what the window looks like. The final comparison must be taken at current main and at your merged head. Don't change code.

1. Merge main: `git -C ~/dev/utils/docket-worktrees/docket-c9s.4-open-build-build merge --no-ff -m "chore(docket-c9s.4): merge main into feat/docket-c9s.4-open-build" origin/main`. Use exactly that title, because publish's review check rejects any other. If the merge conflicts, stop and send t5cg the conflicting paths.
2. Recapture every change key in `~/dev/utils/docket/builds/docket-c9s.4/evidence/manifest.json`, with the same made-up data, sizes, themes and crops as your accepted pictures and the same capture script. Take Before at `origin/main` (the commit you just merged) and After at your new HEAD. Use private headless Sway only, never the owner's window.
3. Compare each new After with your previously accepted After using `magick compare -metric AE`. Under its own heading, explain every differing pixel and say whether main's changes caused it. If an After differs in a way the owner's pick didn't show, stop and report before going further.
4. Overwrite the manifest and the PNGs in `~/dev/utils/docket/builds/docket-c9s.4/evidence/` (same file names).
5. Write the round report with one line `Captured: <origin/main full sha> <new HEAD full sha>` and the AE table. Send `[docket-c9s.4 report] PATH` to t5cg. Don't run the gate (publish runs it), and don't push.

Prefix any cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.

## Read first
- `AGENTS.md`; `docket show docket-c9s.4` in `~/dev/utils/docket`.
- The design round: `builds/docket-c9s.4/report.md`, `builds/docket-c9s.4/evidence/design-pack.md`, and the picked option's pictures in `docket question show docket-q-5299d929a1b8f873 --json` (`design_options["Card shortcut"]`). Match them. Its retired prototype is on `archive/` (Retiring design tip `c73317302f277e4d65878d60e06a4b189c6536f7`): read it for layout, don't merge it.
- How the window focuses a terminal today: `crates/docket-window/src/issue_chat.rs` and the coordinator focus. Builds carry the Herdr label `ticket=<id>`; docket reads Herdr and must work without it.


## Tickets
docket-c9s.4

## Skills
- `tdd`:
  - A live build for a ticket shows the icon on its Board, Work approvals and readable Graph card, and pressing it focuses that build terminal.
  - No build means no control.
  - Herdr absent means no control and no error.
  - A build that ended between drawing and pressing shows "This build ended." and doesn't start anything.
  - A remote build shows "Runs on <machine>".
  - Compact or preview Graph nodes have no icon.
- Model the press as a small state machine (idle, focusing, focused, ended), per the house rule. `ui-patterns`; `verify-before-claiming`.


## Decisions already made
- **Card shortcut** (docket-q-5299d929a1b8f873). The control focuses an existing build terminal; it never starts one.
- Find the build by its `ticket=<id>` label, excluding `role=issue-chat` and scratch terminals.


## Scope and boundaries
- `crates/docket-window` (cards, Graph nodes, the Herdr focus path) plus tests; use docket-platform's Herdr client if a new call is needed there. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Herdr-specific names belong in docket-platform, because the boundary test enforces that.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail on SSH from builds; use cached `origin/main`.
- The machine is loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Siblings in the window:
  - docket-c9s.3 (Work approvals context rows; same cards: watch for overlap).
  - docket-mrx (footer coordinator buttons).
  - docket-1ph.12 (Go approval pictures).
  - docket-ys4 (epic park on Board rows; publishing).

  Merge `origin/main` locally before the final gate; never push.


## Browser checks
None.


## Design
docket-c9s.4 docket-q-5299d929a1b8f873 684e74a8aa163f26d94ece5f6793ddbdf94131d1fa28f5f00ac72c92cab32b5c Card shortcut

## Done when
- The new tests pass and failed before the change.
- Before/after captures for every picked change: `building-dark`, `building-light`, `ended-dark`, `ended-light`, `graph-dark` and `approvals-light`. Take them in a private headless Sway with made-up data and a fake Herdr, never the owner's window, and crop tightly. Write `builds/docket-c9s.4/evidence/manifest.json` per the `pr` skill, with change keys `docket-c9s.4/<change>`.
- Final gate from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-c9s.4 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-c9s.4 report] PATH`, with a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-c9s.4 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-c9s.4-open-build-build. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

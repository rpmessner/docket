# Brief: docket-mrx

## This build
- Ticket: docket-mrx
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-mrx-coord-controls-build on feat/docket-mrx-coord-controls
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-mrx-coord-controls-build
- Base: f8e364126ac4675e58befc9342632ba623d49a88
- Report: ~/dev/utils/docket/builds/docket-mrx/report-r2.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
The footer's coordinator controls always say what each button starts or focuses, and the repo coordinator and chat are reachable whatever ticket is selected. This is the owner's pick, **Direct**:
- The repo button stays first and in place: "Start repo coordinator + chat" or "Focus repo coordinator".
- When the selected ticket or highlighted epic belongs to an initiative, a separate named initiative button sits beside it, such as "Start Atlas release coordinator" or "Focus Atlas release coordinator".
- A standalone ticket shows no initiative control and no placeholder.


## Read first
- `AGENTS.md`; `docket show docket-mrx` in `~/dev/utils/docket` (Why now has the incident).
- The design round: `builds/docket-mrx/report.md` (cause: `view.rs::footer` checks `initiative_line` first, so it replaces `connection_controls`), `builds/docket-mrx/evidence/design-pack.md` (it includes the in-progress and success wording), and the picked option's pictures in `docket question show docket-q-5c879ce69e6dc946 --json` (`design_options["Direct"]`). Match them. Its retired prototype is on `archive/` (Retiring design tip `eefd3e342884e5cf15e926bf529175dcf7d18ecd`): read it, don't merge it.
- `crates/docket-window/src/view.rs` (`footer`), `connection.rs`, `connection/initiative.rs`.


## Tickets
docket-mrx

## Skills
- `tdd`, with one case per picked state:
  - both coordinators live;
  - both absent;
  - repo absent;
  - initiative absent (the stalled chip no longer overlaps Start, which it does today at 658);
  - a standalone ticket (repo only).

  Each button's label names its target. Pressing the repo button never starts an initiative coordinator, and the reverse. The 658 Condense row fits without a third row.
- If the footer's coordinator logic has nontrivial state, keep it in the existing state machine or a small table, per the house rule. `ui-patterns`; `verify-before-claiming`.


## Decisions already made
- **Direct** (docket-q-5c879ce69e6dc946). Both actions and destinations are visible before the first click. No disclosure, no tab bar, and one button per action.


## Scope and boundaries
- `crates/docket-window` (footer, connection controls) plus tests. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail on SSH from builds; use cached `origin/main`.
- The machine is loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Siblings in the window:
  - docket-c9s.4 (card shortcut to the build).
  - docket-1ph.11 (top-bar chat notice; publishing).
  - docket-nwi.34 (capacity footer stall warning; publishing: the same footer area, so merge carefully).

  Merge `origin/main` locally before the final gate; never push.


## Browser checks
None.


## Design
docket-mrx docket-q-5c879ce69e6dc946 a3f5e2c0f359965e44f639a7c5ae8113fc1a73728e417d08b68737d2ee8aa142 Direct


## Done when
- The new tests pass and failed before the change.
- Before/after captures for every picked change: `both-live-1198-dark`, `both-absent-1198-dark`, `repo-absent-658-light`, `initiative-absent-658-light` and `repo-only-658-light`. Take them in a private headless Sway with made-up data and a fake coordinator launcher, never the owner's window, and crop tightly to the footer. Write `builds/docket-mrx/evidence/manifest.json` per the `pr` skill, with change keys `docket-mrx/<change>`.
- Final gate from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-mrx --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-mrx report] PATH`, with a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-mrx --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-mrx-coord-controls-build. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

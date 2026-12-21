# Brief: docket-c9s.2

## This build
- Ticket: docket-c9s.2
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-c9s.2-resume-popover on feat/docket-c9s.2-resume-popover
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-c9s.2-resume-popover
- Base: 4b438090dfa7922a3cd327c71baa33ab37d7cbaa
- Report: ~/dev/utils/docket/builds/docket-c9s.2/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
When the only labelled terminal for a coordinator role is a live shell with no agent in it (what Herdr leaves after a reboot), the window reads "Coordinator: stopped" in the footer and the coordinator popover explains it and offers Resume, which runs the same path as `coordinator-start`. This is the owner's pick "Popover" (docket-q-e019dddfbcc852bd). It covers the repo coordinator and the global coordinator.


## Read first
- `AGENTS.md`; `docket show docket-c9s.2` in `~/dev/utils/docket`.
- `docket question show docket-q-e019dddfbcc852bd --json`: the approved pictures for the Popover option, change keys `bare-shell-1198-dark`, `bare-shell-658-light`, `resume-running`, `resume-failed`, `global-bare-shell`, `context`.
- The mockup round's prototype is the local branch `archive/design/docket-c9s.2-resume` (commit 65f468bb). Read it with `git show 65f468bb` for where the state and the popover live; it is a prototype, not reviewed code, so don't merge or cherry-pick it blind.
- `link.rs` (the coordinator state the window derives) and the footer's coordinator row and popover in `crates/docket-window`.
- The house rule in the root `AGENTS.md`: complex state is a state machine skeleton (`docket-fsm`'s `machine!`). Stopped, resuming, resume failed, live, conflict and no-terminal are states of one machine.


## Tickets
docket-c9s.2

## Skills
- `tdd` at the link seam with fake Herdr listings, one test per case in the ticket's How to check: labelled bare shell reads stopped and offers Resume; a live agent still reads Live; two live agents still read conflict; no labelled terminal still offers Start; and the same for the global role. Plus input tests for the popover: Resume starts, shows running, and a failure shows "Couldn't resume coordinator" with Retry.
- `verify-before-claiming`.


## Decisions already made
- The look is the Popover option as pictured. The footer row says only "Coordinator: stopped"; the explanation and Resume are in the popover. Anything that would look different from the approved pictures: stop and ask me with hc send.
- "Agent running" uses the launcher's existing agent_running rule; don't invent a second test for it.
- Resume calls the same launcher path the window already uses for Start and Focus, so `coordinator-start` does the closing of the stale shell and the session resume. Don't change `coordinator-start` or how terminals are labelled.
- A redesign of the footer's coordinator button is coming separately (docket-mrx: one control must not mean two things by selection). Don't restructure the footer row here beyond the stopped state.
- Evidence: native window captures in private headless Sway with fake Herdr listings and made-up names, before at your base and after at your final head, for all six change keys at the sizes and themes of the approved pictures. Write `~/dev/utils/docket/builds/docket-c9s.2/evidence/manifest.json`, one row per change key (`change`, `before`, `after`), the shape in `builds/docket-xg4.40/evidence/manifest.json`. Files already in that evidence folder are from the mockup round; use new file names.


## Scope and boundaries
- `crates/docket-window` (link state, footer coordinator row, popover) and their tests; `docket-core` only if the derived state lives there. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (4b438090), which is the work branch again but does not yet contain today's merges (the Review desk, #494, is among them). A pull request bringing them to main is being prepared. When I tell you main moved: `git fetch origin main && git merge FETCH_HEAD`, before your final capture and gate.
- Never start, stop, resume or message a real coordinator, and never open, capture or drive the owner's window. Tests and captures use fake listings only. A scratch window opens in headless Sway and is closed before the report.
- Running siblings: docket-xg4.35 (pull request card), docket-2tn (Results counts in `view/needs_you.rs`). Neither touches the footer.


## Browser checks
None.


## Design
docket-c9s.2 docket-q-e019dddfbcc852bd aada37d2a44460ae83c244dcee1b70e9d2ad30fe577fc95dbd3b6a725a39da7a Popover


## Done when
- Every case in the ticket's How to check has a passing test, for the repo role and the global role.
- The six captures match the approved Popover pictures; differences are listed under their own heading in the report.
- Final gate, after merging main if I said it moved, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-c9s.2 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`. If it fails only on the pull-observation lock flake (docket-p9m.19.8), rerun once.
- Report sent as `[docket-c9s.2 report] PATH`, with a `Visual change:` line per change key in its Summary and a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-c9s.2 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-c9s.2-resume-popover. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

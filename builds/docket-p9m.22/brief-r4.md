# Brief: docket-p9m.22

## This build
- Ticket: docket-p9m.22
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-p9m.22-open-prs-build on feat/docket-p9m.22-open-prs
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-p9m.22-open-prs-build
- Base: 7db0b7b17d5e899adfb210d94a813d7c285d6ae9
- Report: ~/dev/utils/docket/builds/docket-p9m.22/report-r4.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Every open pull request on a project's remote shows on the owner's Pull requests screen, including ones docket did not open or cannot approve. Approvable cards come first. Below them, compact cards in the existing **Other target branches** and **Managed on GitHub** sections each give the title, the branch and its real target, the plain reason there is no Approve ("Not opened by docket.", "Targets main, not the work branch (work/…).") and an **Open on GitHub** button. The header reads "N waiting · M open on GitHub". Today, pull request 416 was open on GitHub and absent from the window.


## This round
Tip merge of main at 7a422b75ccd0770afece2a6110f3cbfde73ea1b8 into https://github.com/rpmessner/docket/pull/551 at ee6161bb54b8b1710ceb20d89bcd4647aa60dbf5 failed. Nothing was pushed.
Fix the failure in the build worktree and report again.

    git merge failed:
    Auto-merging crates/docket-window/src/pulls/tests.rs
    Auto-merging crates/docket-window/src/pulls/view.rs
    CONFLICT (content): Merge conflict in crates/docket-window/src/pulls/view.rs
    Auto-merging crates/docket-window/src/view/needs_you.rs
    Automatic merge failed; fix conflicts and then commit the result.
    Recorded preimage for 'crates/docket-window/src/pulls/view.rs'

## Read first
- `AGENTS.md`; `docket show docket-p9m.22` in `~/dev/utils/docket`.
- The design round: `builds/docket-p9m.22/report.md` (cause, UX critique) and the picked option's pictures in `docket question show docket-q-04b6773ee365183b --json` (`design_options["Separate groups"]`). Match them.
- The route: `crates/docket-window/src/view/needs_you/rows.rs` → `pulls.rs::Feed::ledger_pulls` filters on `cache.waiting(pull)`. `pulls/decision.rs::Pull::waiting` excludes `Unrecorded` and `OtherTarget`. `pulls/view.rs::grouped_pull_cards` and `combined_pulls` already render those scopes, but this route never calls them.
- `crates/docket-core/src/pull/receipt/store.rs` (`allows_pull`) and `pull/rules.rs` (`is_epic_close`) are approval preflight; read them, do not change them.


## Tickets
docket-p9m.22

## Skills
- `tdd`, at the window's view-model seam:
  - The Pull requests route lists an `Unrecorded` row and an `OtherTarget` row in their sections, with reason text and a GitHub link, and no Approve.
  - The Needs you count still counts only waiting pulls.
  - The header reads "2 waiting · 4 open on GitHub" on the fixture.
  - An approvable pull is unchanged.
- `ui-patterns` for the reason wording; `verify-before-claiming`.


## Decisions already made
- The owner picked **Separate groups** (docket-q-04b6773ee365183b).
- The GitHub-only rows do not count toward Needs you.
- No Approve, and no Record button, on those rows. Recording stays out of this build.
- Approval rules (`allows_pull`, `is_epic_close`, `waiting` for the count) do not change. The general decision queue is left alone.
- The process half (refusing a coordinator PR made outside `closeout.py publish`) is a skills change, not this build.
- No new tab bar or panel.


## Scope and boundaries
- `crates/docket-window` pull views and their tests. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Stop and ask if one seems needed.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The machine is loaded and the owner is using it: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Running sibling in the window: docket-nwi.34 (lapsed grants in the Stalled lane, capacity line and project tab). Merge `origin/main` before your final gate.


## Browser checks
None.


## Design
docket-p9m.22 docket-q-04b6773ee365183b 2391e734dfbf59bf4e00e735b7e7854673a56929d28107d1d546499b5ff69230 Separate groups

## Done when
- The new tests pass and failed before the change.
- Before/after captures for the picked change `list` at 1198 dark and 658 light. Take them in a private headless Sway with the design round's made-up fixture (two approvable pulls, one not opened by docket, one targeting main), never the owner's window, and crop tightly to the list. Check a longer list too: the GitHub groups below the fold still show in the header count. Write `builds/docket-p9m.22/evidence/manifest.json` per the `pr` skill, with change keys `docket-p9m.22/list-1198-dark` and `docket-p9m.22/list-658-light`.
- Final gate from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.22 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-p9m.22 report] PATH`, with a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.22 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-p9m.22-open-prs-build. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

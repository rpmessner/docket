# Brief: docket-1ph.11

## This build
- Ticket: docket-1ph.11
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-1ph.11-chat-support-build on feat/docket-1ph.11-chat-support
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-1ph.11-chat-support-build
- Base: 3357f7ebe29c6ac73166ee125180968cb61484cd
- Report: ~/dev/utils/docket/builds/docket-1ph.11/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
On a machine whose coordinator-start cannot start an issue chat, the window offers no "Chat about this" or "Retry chat" that fails every time. Each card drops the unavailable action. One notice below the top bar says: **Issue chat unavailable.** Update Skills to install a newer coordinator-start, then reopen Docket. That is the owner's pick, **Hide chat, notice at top**. Where the launcher supports issue chat, the buttons work as today.


## This round
Recapture only. Your accepted build is reviewed. Publish refuses its pictures because main has moved, and main's code changes can change what the window looks like. The final comparison must be taken at current main and at your merged head. Don't change code.

1. Merge main: `git -C ~/dev/utils/docket-worktrees/docket-1ph.11-chat-support-build merge --no-ff -m "chore(docket-1ph.11): merge main into feat/docket-1ph.11-chat-support" origin/main`. Use exactly that title, because publish's review check rejects any other. If the merge conflicts, stop and send t5cg the conflicting paths.
2. Recapture every change key in `~/dev/utils/docket/builds/docket-1ph.11/evidence/manifest.json`, with the same made-up data, sizes, themes and crops as your accepted pictures and the same capture script. Take Before at `origin/main` (the commit you just merged) and After at your new HEAD. Use private headless Sway only, never the owner's window.
3. Compare each new After with your previously accepted After using `magick compare -metric AE`. Under its own heading, explain every differing pixel and say whether main's changes caused it. If an After differs in a way the owner's pick didn't show, stop and report before going further.
4. Overwrite the manifest and the PNGs in `~/dev/utils/docket/builds/docket-1ph.11/evidence/` (same file names).
5. Write the round report with one line `Captured: <origin/main full sha> <new HEAD full sha>` and the AE table. Send `[docket-1ph.11 report] PATH` to t5cg. Don't run the gate (publish runs it), and don't push.

Prefix any cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.

## Read first
- `AGENTS.md`; `docket show docket-1ph.11` in `~/dev/utils/docket`.
- The design round: `builds/docket-1ph.11/report.md` (options, the capability recommendation) and `builds/docket-1ph.11/evidence/design-pack.md`, and the picked option's pictures in `docket question show docket-q-e56d7e6fe74758e8 --json` (`design_options["Hide chat, notice at top"]`). Match them.
- The consumer contract: `crates/docket-core/src/consumer_contract.rs` and `.json`, and how docket reads `~/.config/docket/consumer-contract/launcher.json` (docket-nwi.35).
- Where the window launches issue chats and shows the chat buttons on question, step and pull request cards.


## Tickets
docket-1ph.11

## Skills
- `tdd`:
  - With a launcher declaration lacking issue-chat support, no card offers a working chat button and one notice shows.
  - With support declared, the buttons work as today.
  - The capability is read once at startup without running the launcher, and matched to the effective executable, including configured overrides.
  - A transient failure on a supported launcher keeps today's retry.
  - Focusing a verified live chat works regardless.
- `ui-patterns`; `verify-before-claiming`.


## Decisions already made
- Learn support from the launcher's installer-owned declaration (`launcher.json`), not by parsing `coordinator-start --help` and not by a failed launch.
- Docket defines the declaration field, additively and with an exact name. The skills repo declares it later; do not edit skills. Until skills declares it, issue chat reads as unsupported. Say in the report what skills must write, and the `launcher_fields` or contract line, so docket-nwi.47 can include it.
- The notice sits below the top bar, once, not per card. No new tab bar or panel.


## Scope and boundaries
- `crates/docket-window` (cards, top-bar notice) and the docket-side contract reader in `crates/docket-core`, plus tests. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The machine is loaded and the owner is using it: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Siblings:
  - docket-1ph.10 (failed deliveries on the Review desk).
  - docket-p9m.22 (open pull requests docket cannot approve).
  - docket-p9m.23 (send-back receipt).
  - docket-nwi.47 (consumer contract fields; not started).

  Merge `origin/main` locally before the final gate; never push.


## Browser checks
None.


## Design
docket-1ph.11 docket-q-e56d7e6fe74758e8 f8e85eab4f96d0641b30419090c8df66135e43f9cd7fe39e15ce7adb994c9631 Hide chat, notice at top

## Done when
- The new tests pass and failed before the change.
- Before/after captures for every picked change: `pull-1198-dark`, `question-1198-dark`, `pull-658-light`, `question-658-light`, `notice-1198-dark` and `notice-658-light`. Take them in a private headless Sway with made-up data and a fake launcher declaration, never the owner's window, and crop tightly. Write `builds/docket-1ph.11/evidence/manifest.json` per the `pr` skill, with change keys `docket-1ph.11/<change>`.
- Final gate from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.11 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-1ph.11 report] PATH`, with a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.11 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-1ph.11-chat-support-build. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

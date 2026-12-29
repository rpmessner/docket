# Brief: docket-1ph.12

## This build
- Ticket: docket-1ph.12
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-1ph.12-defect-pics-build on feat/docket-1ph.12-defect-pictures
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-1ph.12-defect-pics-build
- Base: f8e364126ac4675e58befc9342632ba623d49a88
- Report: ~/dev/utils/docket/builds/docket-1ph.12/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
A ticket asking for the owner's Go about something that looks wrong carries the defect's picture. Its approval card on the Review desk shows that picture. This is the owner's pick, **Lead picture**:
- The first attachment shows at 252 × 140 px, and it and the count open the existing viewer.
- A path named only in the prose is flagged as not attached.
- A visual bug with no picture asks for one.

Filing gains a way to attach pictures, and a warning when a visual bug has none.


## This round
Recapture only. Your accepted build is reviewed. Publish refuses its pictures because main has moved, and main's code changes can change what the window looks like. The final comparison must be taken at current main and at your merged head. Don't change code.

1. Merge main: `git -C ~/dev/utils/docket-worktrees/docket-1ph.12-defect-pics-build merge --no-ff -m "chore(docket-1ph.12): merge main into feat/docket-1ph.12-defect-pictures" origin/main`. Use exactly that title, because publish's review check rejects any other. If the merge conflicts, stop and send t5cg the conflicting paths.
2. Recapture every change key in `~/dev/utils/docket/builds/docket-1ph.12/evidence/manifest.json`, with the same made-up data, sizes, themes and crops as your accepted pictures and the same capture script. Take Before at `origin/main` (the commit you just merged) and After at your new HEAD. Use private headless Sway only, never the owner's window.
3. Compare each new After with your previously accepted After using `magick compare -metric AE`. Under its own heading, explain every differing pixel and say whether main's changes caused it. If an After differs in a way the owner's pick didn't show, stop and report before going further.
4. Overwrite the manifest and the PNGs in `~/dev/utils/docket/builds/docket-1ph.12/evidence/` (same file names).
5. Write the round report with one line `Captured: <origin/main full sha> <new HEAD full sha>` and the AE table. Send `[docket-1ph.12 report] PATH` to t5cg. Don't run the gate (publish runs it), and don't push.

Prefix any cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.

## Read first
- `AGENTS.md`; `docket show docket-1ph.12` in `~/dev/utils/docket`.
- The design round: `builds/docket-1ph.12/report.md`, which includes the filing proposal: a CLI-managed `## Pictures` list, public pinned `pr-assets` URLs versus local git-ignored evidence, `--picture`, and warn rather than refuse. Also `builds/docket-1ph.12/evidence/design-pack.md`, and the picked option's pictures in `docket question show docket-q-f0fd27278cc8d041 --json` (`design_options["Lead picture"]`). Match them.
- How questions carry evidence today, the existing picture viewer, and the Go approval card on the Review desk.
- docket-e7x.5 (the local design pictures setting), for the evidence policy.


## Tickets
docket-1ph.12

## Skills
- `tdd`:
  - `docket new … --picture REF` (repeatable, in viewer order) and `docket attach ID --picture REF` write the `## Pictures` list.
  - An explicitly supplied invalid reference is an error.
  - Paths named only in prose are never followed.
  - Filing a visual bug with no picture warns and prints the repair command.
  - The Go approval card shows the lead picture and count with one or several pictures, flags a prose-only path, and asks for a picture when there is none.
  - Approve and Keep in Backlog are unchanged.
- `ui-patterns`; `verify-before-claiming`.


## Decisions already made
- The owner picked **Lead picture** (docket-q-f0fd27278cc8d041).
- Filing follows the design round's proposal:
  - The ticket Markdown keeps paths or pinned URLs, not pixels.
  - Public projects use same-project `pr-assets` URLs pinned to a full commit.
  - Private, unlinked or local-mode projects use a relative PNG in the host checkout's git-ignored evidence.
  - A local path never becomes a public upload.
  - A paired window asks the project host for local attachments; it does not read its own filesystem.
- Filing warns, and does not refuse, when a visual bug has no picture.
- The skills-side filing rule is a separate skills change; do not edit skills. Give its wording in the report.


## Scope and boundaries
- `crates/docket-core` (ticket pictures, validation), `crates/docket-cli` (`new --picture`, `attach`), `crates/docket-window` (approval card), and tests. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The machine is loaded and the owner is using it: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Siblings on the Review desk:
  - docket-1ph.10 (failed deliveries).
  - docket-1ph.11 (chat buttons and notice).
  - docket-p9m.22 (open pull requests).
  - docket-p9m.23 (send-back receipt).
  - docket-nwi.43 (visual-change answers, publishing).

  Merge `origin/main` locally before the final gate; never push.


## Browser checks
None.


## Design
docket-1ph.12 docket-q-f0fd27278cc8d041 f3d8741af2d94ae4c7929bf34b1e9032d86bfd51e6e8f71f4310bc3819214df7 Lead picture

## Done when
- The new tests pass and failed before the change.
- Before/after captures for the picked changes `one-picture` and `several-pictures`, at the Review desk's real width (dark) and at 658 light, plus an extra capture of the card with no picture. Use a private headless Sway with made-up data, never the owner's window, and crop tightly. Write `builds/docket-1ph.12/evidence/manifest.json` per the `pr` skill, with change keys `docket-1ph.12/<change>` (extra states under `extra`).
- Final gate from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.12 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-1ph.12 report] PATH`, with a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.12 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-1ph.12-defect-pics-build. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

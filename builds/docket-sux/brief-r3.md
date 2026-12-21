# Brief: docket-sux

## This build
- Ticket: docket-sux
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-sux-pr-type on feat/docket-sux-pr-type
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-sux-pr-type
- Base: 4b438090dfa7922a3cd327c71baa33ab37d7cbaa
- Report: ~/dev/utils/docket/builds/docket-sux/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Each pull request card names its project type (Personal, Prototyping, Production) beside the project, and for personal and prototyping it shows what is still missing before the pull request can merge without the owner's Approve, as small chips next to the branch name. This is the owner's pick "Inline requirements" (docket-q-6b5085900809418f). The chips disappear as the gate and review land; a protected-path change reads "Needs Approve: changes protected paths"; a production card only gains its type label.


## This round
Main is the work branch again and now contains everything your branch was built on, plus two footer pull requests: #497 merged as ebdd0dab. This is a short merge round so the pull request's pictures and gate name the head that will be published. No behaviour change is asked for.

1. `git fetch origin main && git merge origin/main` (ebdd0dab). A trial merge has no conflicts.
2. Rebuild and retake your After captures at the merged head, same fixture, sizes and themes. Compare each with the capture you already have (`magick compare -metric AE`); report the differing-pixel count per picture. If anything differs outside the footer, stop and say what. Take the Before captures at ebdd0dab the same way, so the report's `Captured:` line reads `ebdd0dab<full> <your new head>`. Update `evidence/manifest.json` if any filename changes.
3. Final gate once, from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-sux --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. The machine's gate queue is long today; a timeout spent entirely queued is not a failure: rerun. If it fails only on the pull-observation lock flake (docket-p9m.19.8), rerun once.
4. Report to the path in this brief: the merge, the pixel counts, the new `Captured:` line and the gate result. Send `[docket-sux report] PATH` to t5cg. Don't push.

Running siblings: docket-1ph.9 (Review desk), docket-xg4.46 (Pictures list), docket-xg4.44 (Stalled rule; touches the footer chip and Board lanes).

## Read first
- `AGENTS.md`; `docket show docket-sux` in `~/dev/utils/docket`.
- `docket question show docket-q-6b5085900809418f --json`: the approved pictures, change keys `personal-1198-dark`, `personal-658-light`, `mixed-1198-dark`, `mixed-658-light`.
- The typed verdict this reads from: docket-p9m.20 (pull request 475, merged) and `docket pull show URL --json` with its reasons (`type_personal`, `type_prototyping`, `blocked`, what is missing at this head). The card shows what the verdict already says; it computes nothing new.
- The mockup round's prototype: local branch `archive/design/docket-sux-pr-type`, and `builds/docket-sux/report.md` in the main checkout. Port what works; don't merge it.
- The pull request cards as they are now: `crates/docket-window/src/pulls/view.rs`. They changed with the Review desk (#494) and the Change list (#492): All projects shows full cards with inline actions.


## Tickets
docket-sux

## Skills
- `tdd` at the card's render seam with fixture verdicts: personal with gate and review missing (two chips), with only review missing (one), with nothing missing (none); prototyping; a protected-path change; production (label only). Use the existing pull request button tests' fixtures.
- `verify-before-claiming`.


## Decisions already made
- The look is the "Inline requirements" option as pictured. The cards under it changed since the pictures were made: if the type label or the chips can't sit where pictured on the current cards (per project and All projects), stop before the final captures and send me your proposal pictures as `[docket-sux images] <folder>` with one line per change saying what differs; the owner decides from pictures, not words.
- The verdict and Approve do not change. The card never claims a pull request may merge; it lists what the verdict says is missing.
- Evidence: native captures in private headless Sway, made-up projects, before at your base and after at your final head, for the four change keys. The owner has rejected pictures twice today because the right-hand panel's tab bars were in them: crop every picture to the pull request cards, with no tab bar in frame. Write `~/dev/utils/docket/builds/docket-sux/evidence/manifest.json`, one row per change key (`change`, `before`, `after`), new file names.


## Scope and boundaries
- Pull request cards in `crates/docket-window/src/pulls/` and their tests. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (4b438090), the work branch again; it lacks today's merges, including the current cards. Before you start: `git merge origin/feat/docket-dnc.37.3-split-desk` (cached ref, 87e8c8a9; no conflicts in a trial). When I tell you main moved, merge main before the final capture and gate.
- A parked build, docket-xg4.35 (branch `feat/docket-xg4.35-pr-card-fitted`, head 4ad99cb8), changes the same cards' padding and adds Copy number to the card header on hover. It is held and not merged; keep your chips out of the header's right end so the two can merge.
- Running siblings: footer (docket-c9s.2, docket-xg4.29), macOS menus (docket-e8q), Herdr reads (docket-c9s.5), document reader (docket-7h9).


## Browser checks
None.


## Design
docket-sux docket-q-73b199b377e3f57a 0cacc8efb3ca8597167435995205008db6c5379dde5727c457612b3efa04b43d Chips on the branch row

## Done when
- The render tests above pass and the four captures match the approved pictures; differences are listed under their own heading.
- Final gate, after merging main if I said it moved, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-sux --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`. If it fails only on the pull-observation lock flake (docket-p9m.19.8), rerun once.
- Report sent as `[docket-sux report] PATH`, with a `Visual change:` line per change key and a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-sux --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-sux-pr-type. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

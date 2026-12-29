# Brief: docket-1ph.10

## This build
- Ticket: docket-1ph.10
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-1ph.10-delivery-build on feat/docket-1ph.10-failed-delivery
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-1ph.10-delivery-build
- Base: 3357f7ebe29c6ac73166ee125180968cb61484cd
- Report: ~/dev/utils/docket/builds/docket-1ph.10/report-r6.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
A failed delivery (an answer, approval or Go mark that did not reach the coordinator) is itself something that needs the owner, and it shows where he already looks:
- **Review desk:** a tinted, explicitly labelled **priority row** above ordinary items, with **Resend** on it, counted in the desk's count. While one exists, the desk never says "Nothing is waiting on you".
- **Project tab:** the red `!` tooltip keeps the coordinator line and adds the warning sentence, for example "1 answer was not delivered. Choose Resend on the Review desk."
- **Wording:** every sentence in `warning_text` names a control that exists on today's screens.


## This round
Recapture only. Your accepted build is reviewed. Publish refuses its pictures because main has moved, and main's code changes can change what the window looks like. The final comparison must be taken at current main and at your merged head. Don't change code.

1. Merge main: `git -C ~/dev/utils/docket-worktrees/docket-1ph.10-delivery-build merge --no-ff -m "chore(docket-1ph.10): merge main into feat/docket-1ph.10-failed-delivery" origin/main`. Use exactly that title, because publish's review check rejects any other. If the only conflict is your own `tickets/docket-1ph.10.md` and your side differs from main's only in its `stage:` line, take main's side (`git checkout --theirs` that file, then `git add` it) and say so in the report. Any other conflict: stop and send t5cg the conflicting paths.
2. Recapture every change key in `~/dev/utils/docket/builds/docket-1ph.10/evidence/manifest.json`, with the same made-up data, sizes, themes and crops as your accepted pictures and the same capture script. Take Before at `origin/main` (the commit you just merged) and After at your new HEAD. Use private headless Sway only, never the owner's window.
3. Compare each new After with your previously accepted After using `magick compare -metric AE`. Under its own heading, explain every differing pixel and say whether main's changes caused it. If an After differs in a way the owner's pick didn't show, stop and report before going further.
4. Overwrite the manifest and the PNGs in `~/dev/utils/docket/builds/docket-1ph.10/evidence/` (same file names).
5. Write the round report with one line `Captured: <origin/main full sha> <new HEAD full sha>` and the AE table. Send `[docket-1ph.10 report] PATH` to t5cg. Don't run the gate (publish runs it), and don't push.

Prefix any cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.

## Read first
- `AGENTS.md`; `docket show docket-1ph.10` in `~/dev/utils/docket`, including the owner's note (discoverability).
- The design round: `builds/docket-1ph.10/report.md` and `builds/docket-1ph.10/evidence/design-pack.md` (picture index, all `warning_text` branches), and the picked option's pictures in `docket question show docket-q-911c51e08d2ba0d0 --json` (`design_options["Priority row"]`). Match them.
- `crates/docket-window/src/view.rs` `repo_button` (the tooltip uses `connection_text(root, true)`, which drops the warning). `crates/docket-window/src/wake.rs` `warning_text`. The Review desk (`view/needs_you/`), its count and empty state. `docket ui state` `coordinator_warnings` and `undelivered_answers`.
- Related: docket-krs (the pull request card shows undelivered approvals).


## Tickets
docket-1ph.10

## Skills
- `tdd` at the window's view-model seam:
  - With one undelivered answer, the desk lists a priority row with Resend and counts 1, and does not say "Nothing is waiting on you".
  - With an ordinary question as well, it counts 2 and keeps the question.
  - Resend clears the row and the `!` on success.
  - The tab tooltip includes both the coordinator line and the warning.
  - Every `warning_text` branch names a reachable control.
- `ui-patterns` for the wording; `verify-before-claiming`.


## Decisions already made
- The owner picked **Priority row** (docket-q-911c51e08d2ba0d0), with the shared tooltip change.
- Failed approvals and Go marks get the same row treatment as answers, if docket records them as undelivered. If one kind has no record to read, say so in the report instead of inventing one.
- No new tab bar or panel. History keeps its existing cards.


## Scope and boundaries
- `crates/docket-window` (desk, tab tooltip, `warning_text`) and their tests. Change core only if the window lacks a read it needs, and say why. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The machine is loaded and the owner is using it: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Siblings in the Review desk and pull request screens:
  - docket-p9m.22 (open pull requests docket cannot approve).
  - docket-p9m.23 (send-back receipt on the pull request card).
  - docket-nwi.34 (lapsed grants).

  Merge `origin/main` locally before the final gate; never push.


## Browser checks
None.


## Design
docket-1ph.10 docket-q-911c51e08d2ba0d0 86a747575552855c983086bd6f8286e43b7d97ade780f0f445f8b96920e8a289 Priority row

## Done when
- The new tests pass and failed before the change.
- Before/after captures for every picked change: `single-1198-dark`, `mixed-1198-dark`, `single-658-light`, `mixed-658-light`, `tooltip-1198-dark` and `tooltip-658-light`. Use the design round's fixture in a private headless Sway with a stubbed transport, never the owner's window or live Herdr, and crop tightly. Write `builds/docket-1ph.10/evidence/manifest.json` per the `pr` skill, with change keys `docket-1ph.10/<change>`.
- Final gate from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.10 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-1ph.10 report] PATH`, with a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.10 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-1ph.10-delivery-build. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

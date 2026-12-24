# Brief: docket-c9s.3

## This build
- Ticket: docket-c9s.3
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-c9s.3-context-build on feat/docket-c9s.3-work-context
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-c9s.3-context-build
- Base: f8e364126ac4675e58befc9342632ba623d49a88
- Report: ~/dev/utils/docket/builds/docket-c9s.3/report-r7.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
In Work approvals, each ticket row tells the owner where it sits in the larger work, so he can judge it without opening the graph or the epic. This is the owner's pick, **Compact lines**: aligned labelled lines under each ticket header, with the proposal answers full width below them. The four facts are Epic, Dependencies, Queue and Origin. A standalone ticket shows no empty placeholder.


## This round
Recapture only. Your accepted build is reviewed. Publish refuses its pictures because main has moved, and main's code changes can change what the window looks like. The final comparison must be taken at current main and at your merged head. Don't change code.

1. Merge main: `git -C ~/dev/utils/docket-worktrees/docket-c9s.3-context-build merge --no-ff -m "chore(docket-c9s.3): merge main into feat/docket-c9s.3-work-context" origin/main`. Use exactly that title, because publish's review check rejects any other. If the only conflict is your own `tickets/docket-c9s.3.md` and your side differs from main's only in its `stage:` line, take main's side (`git checkout --theirs` that file, then `git add` it) and say so in the report. Any other conflict: stop and send t5cg the conflicting paths.
2. Recapture every change key in `~/dev/utils/docket/builds/docket-c9s.3/evidence/manifest.json`, with the same made-up data, sizes, themes and crops as your accepted pictures and the same capture script. Take Before at `origin/main` (the commit you just merged) and After at your new HEAD. Use private headless Sway only, never the owner's window.
3. Compare each new After with your previously accepted After using `magick compare -metric AE`. Under its own heading, explain every differing pixel and say whether main's changes caused it. If an After differs in a way the owner's pick didn't show, stop and report before going further.
4. Overwrite the manifest and the PNGs in `~/dev/utils/docket/builds/docket-c9s.3/evidence/` (same file names).
5. Write the round report with one line `Captured: <origin/main full sha> <new HEAD full sha>` and the AE table. Send `[docket-c9s.3 report] PATH` to t5cg. Don't run the gate (publish runs it), and don't push.

Prefix any cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.

## Read first
- `AGENTS.md`; `docket show docket-c9s.3` in `~/dev/utils/docket` (its notes have the owner's answer on which facts to show: docket-q-16ff43c35bd74285).
- The design round: `builds/docket-c9s.3/report.md` (including "Where the four facts come from" and the critique) and `builds/docket-c9s.3/evidence/design-pack.md`. The picked option's pictures are in `docket question show docket-q-f42b87c68d46168a --json` (`design_options["Compact lines"]`). Match them.
- `crates/docket-window/src/go/view.rs`, `go/new.rs`; how the window loads tickets, the graph, and the slot queue (`Queued.place`, `Reading.free`).


## Tickets
docket-c9s.3

## Skills
- `tdd`:
  - A ticket under an epic shows Epic (nearest epic's title, its one-line For you answer, closed/total), Dependencies (direct `blocked_by` waits and direct unblocks, by name), Queue and Origin lines.
  - A standalone ticket omits Epic.
  - Groups with nothing to say are omitted, never left as empty placeholders.
  - Long values wrap without clipping at 1198 and 658.
  - Approve, keep and move are unchanged.
- `ui-patterns`; `verify-before-claiming`.


## Decisions already made
- **Compact lines**, with the round's critique applied: a 12px gap after the fact list, before the first proposal answer. Use 12px text for metadata only, and test long real values before settling type size.
- **Epic:** follow `Ticket.parent` to the nearest epic. Use its title, the first sentence of its `For you` (there is no goal field), and graph closed/total.
- **Dependencies:** direct edges only. Not the ranker's transitive unblock count.
- **Queue:** show only what exists today. For a ticket already in the line, show its place and free slots. For an unapproved ticket, show the current line ("N waiting · M free"). No forecast like "would enter at #1": that needs a read-only admission preview, which is out of this build. Say so in the report as a follow-up for me to file.
- **Origin:** show only recorded facts: `discovered_from` (the source ticket, by name) and the filing date, labelled as filing ("Filed Dec 20"), never as who raised it. Inbox or owner-request provenance appears only where the record already carries it. The general provenance gap goes in the report as a follow-up.


## Scope and boundaries
- `crates/docket-window` (Work approvals rows and proposal card) plus tests; read-only use of core ticket, graph and slot data. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions go to the coordinator with hc send. `git fetch` can fail on SSH from builds; use cached `origin/main`.
- The machine is loaded and the owner is using it: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Siblings in the window:
  - docket-1ph.10 (Review desk failed deliveries).
  - docket-1ph.11 (chat notice).
  - docket-1ph.12 (Go approval card pictures; same Work approvals area: watch for overlap in go/ files).
  - docket-nwi.34 (Stalled column).

  Merge `origin/main` locally before the final gate; never push.


## Browser checks
None.


## Design
docket-c9s.3 docket-q-f42b87c68d46168a 48505bb9a206ba51e3d58877342bd9fbe7431a21bc413a471c95dec33cd6a837 Compact lines

## Done when
- The new tests pass and failed before the change.
- Before/after captures for every picked change: `rows-1198-dark`, `rows-658-light`, `proposal-1198-dark` and `proposal-658-light`. Take them in a private headless Sway with made-up data, never the owner's window, and crop tightly. Add an extra capture of a standalone ticket and one with long values. Write `builds/docket-c9s.3/evidence/manifest.json` per the `pr` skill, with change keys `docket-c9s.3/<change>`.
- Final gate from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-c9s.3 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-c9s.3 report] PATH`, with a `## Review notes` section and the two follow-ups (queue forecast, provenance).
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-c9s.3 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-c9s.3-context-build. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

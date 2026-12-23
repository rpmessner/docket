# Brief: docket-c9s.3

## This build
- Ticket: docket-c9s.3
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-c9s.3-context-build on feat/docket-c9s.3-work-context
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-c9s.3-context-build
- Base: f8e364126ac4675e58befc9342632ba623d49a88
- Report: ~/dev/utils/docket/builds/docket-c9s.3/report-r5.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
In Work approvals, each ticket row tells the owner where it sits in the larger work, so he can judge it without opening the graph or the epic. This is the owner's pick, **Compact lines**: aligned labelled lines under each ticket header, with the proposal answers full width below them. The four facts are Epic, Dependencies, Queue and Origin. A standalone ticket shows no empty placeholder.


## This round
Tip merge of main at 7a422b75ccd0770afece2a6110f3cbfde73ea1b8 into https://github.com/rpmessner/docket/pull/546 at a54efc8cc8a08650c78d553d784c425f5be93faa failed. Nothing was pushed.
Fix the failure in the build worktree and report again.

    git merge failed:
    Auto-merging crates/docket-window/src/go/new.rs
    CONFLICT (content): Merge conflict in crates/docket-window/src/go/new.rs
    Auto-merging crates/docket-window/src/go/view/awaiting.rs
    CONFLICT (content): Merge conflict in crates/docket-window/src/go/view/awaiting.rs
    Auto-merging crates/docket-window/src/go/view/ledger.rs
    CONFLICT (content): Merge conflict in crates/docket-window/src/go/view/ledger.rs
    Auto-merging crates/docket-window/src/go/view/requests.rs
    Auto-merging crates/docket-window/src/input_tests.rs
    Auto-merging crates/docket-window/src/input_tests/board_lanes/initline.rs
    CONFLICT (content): Merge conflict in crates/docket-window/src/input_tests/board_lanes/initline.rs
    Auto-merging crates/docket-window/src/input_tests/machines/studio.rs
    Auto-merging crates/docket-window/src/input_tests/wake.rs
    Automatic merge failed; fix conflicts and then commit the result.
    Recorded preimage for 'crates/docket-window/src/go/new.rs'
    Recorded preimage for 'crates/docket-window/src/go/view/awaiting.rs'
    Recorded preimage for 'crates/docket-window/src/go/view/ledger.rs'
    Recorded preimage for 'crates/docket-window/src/input_tests/board_lanes/initline.rs'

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

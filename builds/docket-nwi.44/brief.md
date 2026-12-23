# Brief: docket-nwi.44

## This build
- Ticket: docket-nwi.44
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.44-hold-until on feat/docket-nwi.44-hold-until
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.44-hold-until
- Base: f8e364126ac4675e58befc9342632ba623d49a88
- Report: ~/dev/utils/docket/builds/docket-nwi.44/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
A ticket waiting for a date (a measurement week, a scheduled check) can be held until that date. It isn't reported stale or stalled before then, and is reported clearable after. Today the only timed hold is `condition:harness --reset-at`, which mislabels the wait.


## Read first
- `AGENTS.md`; `docket show docket-nwi.44` in `~/dev/utils/docket`.
- Hold kinds and timed holds: `crates/docket-cli/src/write.rs` (`hold --waits-on`, `--reset-at`), `crates/docket-core/src/pickup.rs`, `crates/docket-core/src/stalled.rs` and `stalled/usage_limit.rs`, and the tests in `crates/docket-core/tests/{pickup,go,slot_holds}.rs`, `crates/docket-cli/tests/{stalled,pickup}.rs`.
- The window's stalled display: `crates/docket-window/src/input_tests/stalled_display.rs`. Read it so the new kind reads correctly there; don't restyle anything.
- `docket hold --list --json` and how the dispatch script `~/dev/utils/skills/skills/dispatch/scripts/go-state.py` reads stale holds (read only: skills is another repo).


## Tickets
docket-nwi.44

## Skills
- `tdd`:
  - `docket hold ID --waits-on until:<UTC RFC 3339>` records a date hold.
  - Before the time it is neither stale nor stalled; after the time it is clearable.
  - A malformed or non-UTC time, or one in the past, is refused with a plain message.
  - Other hold kinds are unchanged.
  - JSON output names the kind and time.
- `verify-before-claiming`.


## Decisions already made
- Kind spelling: `until:<UTC RFC 3339>`, such as `until:2026-12-27T21:27:00Z`, beside the existing `condition:` and ticket waits. Use the same timed-hold path as `--reset-at`, not a second mechanism.
- Additive JSON only. Name any new field in the report for docket-nwi.47 (consumer contract) and for the skills side (go-state).
- Don't re-hold docket-p9m.19.4 yourself: the coordinator does that after merge. Say the command in the report.
- No visible window change beyond the hold's existing wording path. If the stalled display would need new wording, keep it to the existing text pattern and say so.


## Scope and boundaries
- `crates/docket-core` (hold kinds, pickup, stalled) and `crates/docket-cli` (hold parsing, catalog/help), plus tests. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send. `git fetch` can fail on SSH from builds; use cached `origin/main`.
- The machine is loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Siblings:
  - docket-nwi.46 (owner-stop holds free slots; touches holds and slot reading).
  - docket-nwi.34 (lapsed grants in stalled; publishing).
  - docket-nwi.45 (after-pick kind; publishing).

  Merge `origin/main` locally before the final gate; never push.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The new tests pass and failed before the change.
- Final gate from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.44 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-nwi.44 report] PATH`, with a `## Review notes` section, any new JSON field and the re-hold command for docket-p9m.19.4.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.44 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.44-hold-until. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

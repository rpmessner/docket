# docket-bv2 report

Branch `fix/docket-bv2-viewer-limit` in `~/dev/utils/docket-viewerlimit`. HEAD `09bbc54d` (merge of `453743d6`, PR 368, into the branch). Not pushed, no PR.

## Summary

`docket pull check-body` now applies the window's picture limit. The limit is one constant, `docket_core::evidence::PICTURE_LIMIT` (16), and the window's `images::COUNT` is an alias for it. `check-body` counts every picture in body order, including pictures outside tables, and names each required Before/After capture that falls past the first 16.

- Gap text: `<ticket>/<change>: beyond the window's first 16, picture N <Before|After>`.
- The window's picture filter (`endpoint`) moved from `docket-window` into `docket-core::forge` so both crates count the same pictures. `evidence::picture_order` applies the source filter and dedupes; both the viewer and `check_body` use it.
- `question/design.rs` and the window's "Outside viewer" text read the constant instead of a literal 16.

## Evidence

- New tests at the `check_body` seam, failing before the fix: `pictures_past_the_window_limit_are_named` (six extra pictures before a seven-change Evidence table produce exactly four gaps: step6 Before/After at pictures 17/18, step7 Before/After at 19/20; `check` agrees) and `pictures_after_the_evidence_table_pass_within_the_window_limit`.
- PR 367 (`rpmessner/docket`, head `c2c6a24e`), built from the real body:
  - Current body order: `docket pull check-body` returns `complete: true`, no gaps.
  - Reconstructed failing order (the six "Not pictured" pictures moved before `## Evidence`): gaps for `docket-2ht.7/waiting-hook-1198-dark` Before (picture 17) and After (picture 18), and `docket-2ht.7/waiting-reconnect-658-dark` Before (19) and After (20).
  - The brief's example said "after is picture 19". The actual count for `waiting-hook-1198-dark` After is 18; I report the measured value.
- `cargo test -p docket-core`: all suites pass. `cargo test -p docket-window pulls::`: 51 passed.

## Merge Danger

- Door: none (no persistence, wire format or CLI flag change). Public API: `docket_core::forge::endpoint` and `docket_core::evidence::{PICTURE_LIMIT, picture_order}` are new public items.
- Blast radius: `check-body` and `check` results for bodies with more than 16 pictures; the window's viewer picture set is unchanged (same rule, same constant).
- Design: none. Nothing a user sees changes beyond the check-body output, so no captures or Try it.

## Review notes

Standards:
- Clippy: the first gate failed on `format_collect` and `format_push_string` in my test helper. Rewritten as `Vec<String>` joins; separate commit `315b1635`.
- `cargo fmt --all` clean. No `#[allow]` or lint relaxation.

Spec:
- The brief's named behaviours are covered: failing-first test, real PR 367 case, same constant in both crates, gap names each out-of-range capture with side.
- Open: no test that images inside block quotes count the same way in the window and in core. Core's `Body` now records them (nested-loop push); the window's markdown parser was not exercised against them.

Risk:
- Concurrency and persistence: none touched.
- Shared config: the constant is in core; the window alias keeps existing `images::COUNT` callers unchanged.
- Fixed: none outstanding from Critical/Important review.

## Commits

- `646ffae6` fix(docket-bv2): check-body applies the window's picture limit
- `315b1635` test(docket-bv2): build picture fixtures without format-push lints
- `09bbc54d` merge of `453743d6` (PR 368) into the branch, at the coordinator's request, no conflicts

## Final gate

Command (from the main checkout, as in the brief):
`flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-bv2 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`

Output at `09bbc54d`: `check_gate docket-bv2: ok`, `gates fix/docket-bv2-viewer-limit: ok` (exit 0). The earlier failing run at `315b1635` is in `builds/docket-bv2/gate-fail-1.log`.

## Try it

Not applicable: Design is none and nothing a user sees changes beyond check-body output. No preview started, no walkthrough recorded.

## Remaining work and discovered work

- Nothing in scope remains.
- Not created as tickets (coordinator to file if wanted): the gate's closeout output warns that `docket-2ht.7` has no Go mark, and several tickets are uncommitted for over 24 hours. Not caused by this change.
- Scratch test sessions: none started; no `hc kill` addresses to list.

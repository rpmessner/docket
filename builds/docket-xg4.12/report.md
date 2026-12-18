# Report: docket-xg4.12

Implemented the approved **No blockers line** design (`docket-q-eca4d1e665ff98d6`) in the ticket reader on `feat/docket-xg4.12-reader-empty`. Branch now includes integration tip `fe504ca8` (PR 365) at HEAD `9a077af8`.

## Summary

- `drawer.rs`: empty Waiting on / Unblocks sections replaced by one muted `No blockers` line; child, waiting-on and unblocks rows ruled like `List`, status pills flush right in one column; bracketed counts on populated headings.
- `go/reader.rs`: approval footer actions right-aligned (658 px: one flush-right cluster; 1198 px: aligned right on both rows). Left receipt keeps its place.
- Tests: `input_tests/reader_empty.rs` (6 window-seam tests incl. `Request::Shot` capture harness).

## Evidence

Whole-window `Request::Shot` captures, synthetic `harbor` data, in `~/dev/utils/docket/builds/docket-xg4.12/evidence/`.

- Before: integration tip `fe504ca8` without this change (recaptured this round; earlier before captures were at `783567ea` / `55216cd4`, superseded).
- After: HEAD `9a077af8`.
- `manifest.json` entries (unchanged shape): `docket-xg4.12/{1198-dark,1198-light,658-dark,658-light}` → `before-<view>.png` / `after-<view>.png`.
- The after `1198-dark` shows `No blockers`, `Children (5)` with flush-right pills, and right-aligned footer, matching the approved picture.

## Merge danger

- Shared `approval_panel` layout is used by the far reader too; covered by existing `reader_park`, `approved_work`, `machines`, `selection`, `visual_system` tests (all pass).
- The integration tip's list header change (PR 364) is visible in the after capture (search box and `= Approved` glyph). Not part of this build; I did not change it. Flagged for the list-header owner (docket-xg4.11).

## Gates

- Final gate, directly under the shared lock, at HEAD `9a077af8`:
  `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` → exit 0 (`advisories ok, bans ok, licenses ok, sources ok`, `lint floor ok (68 entries, 6 crates)`, `text guard ok (1341 tests, 0 expectations)`).
- Closeout receipt (`gates.json`, tip `9a077af8`): `closeout.py gate docket-xg4.12 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → `check_gate ok`, `gates ok`, exit 0.
- Note: an earlier closeout attempt at `bbe2a44e` failed on `cargo deny`'s advisory-DB fetch (no network from the sandbox). It passed on retry at `9a077af8`. A flaky `docket-core` `coordinator::parking` test (`WouldBlock`) failed once at `87fbc2ad`, passed 3/3 in isolation, and the full gate passed on rerun.

## Commits

- `200985d0` feat(reader): compact empty blockers, ruled status rows, right-aligned footer (docket-xg4.12)
- `87fbc2ad` merge 55216cd4
- `bbe2a44e` merge a354ddea (PR 364)
- `9a077af8` merge fe504ca8 (PR 365) — passing HEAD

## Review notes

- Standards: clippy/fmt clean through the gate; no `#[allow]`/`#[expect]` added (0 expectations).
- Spec: implemented against the approved pictures; no scope beyond them.
- Risk: no persistence, wire, or public API changes.
- Open: none in this build. Observed `= Approved` glyph in the list header is upstream (PR 364), not this build.

## Remaining work

None.

## Try it

- Browser checks: none (native GPUI window; no devserve/walkthrough applies).
- Scratch windows / child terminals started: none. Temporary worktrees at `/tmp/xg412-before` were removed.
- Reproduce: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib -- input_tests::reader_empty` from `~/dev/utils/docket-readerbuild`.

# Withdrawn questions: Ledger

**Ready for coordinator close-out.** Withdrawn questions leave the Questions queue and appear in Answered as flat, date-sorted rows. They keep the Answered title, ticket and chevron guides. Expand a row to see the ask, options and evidence; Recommended sits beside its option. All and Withdrawn lead the filter strip as a pair. The Answered count still counts only answered questions. No question records, workflows or answer actions changed.

Commits: `0ee0d078824af225ef834c0f317335c7e6a484b2` (feature and rendered tests), `ce8e59adf1639707c35bf4704e19010b8e272fdc` (lint fixes). The branch is clean; nothing pushed.

## Evidence

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc ce8e59adf1639707c35bf4704e19010b8e272fdc

The six approved pairs are in `builds/docket-xg4.27/evidence/compare/<key>/{before,after}.png` in the main checkout:

| Key | What to inspect |
| --- | --- |
| `compact-1198-dark` | Flat row between Dec 18 and Dec 16, with the same column starts as the answers. |
| `compact-658-light` | Same columns; the title wraps rather than displacing the ticket or date. |
| `expanded-1198-dark` | Indented details with a single Recommended pill beside its option. |
| `expanded-658-light` | Same disclosure and evidence, with subsequent rows pushed down. |
| `filtered-1198-dark` | Withdrawn alone, with All adjacent and Answered still at five. |
| `filtered-658-light` | Same filter result in the narrow Decisions pane. |

The extra `questions-1198-dark` and `questions-658-light` pairs show the empty queue before and after. Use only the six approved keys in the PR comparison table. Before captures use the integration tip's production code and the same rendered fixture driver; on that tip there is no withdrawn row to expand or filter, so those before panels remain on All. The final-head capture run passed; all eight after PNGs were byte-identical to the visually reviewed set.

- **RED:** `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked withdrawn -- --nocapture` reproduced the withdrawn recommendation leaking into Questions and All showing five rows instead of six on the tip.
- **GREEN:** `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked input_tests::answered` passed all 11 tests. Rendered checks cover placement and sort, aligned columns, collapse/expand, recommendation placement, evidence open/back, Enter and Space, filter counts, and a project containing only a withdrawn question. The existing 500-row test also passed reload and Back/Forward scroll restoration.
- **Tracker and tree:** `docket check` in the main checkout returned `valid: true` with existing queue warnings; `git diff 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc...HEAD --check` was clean. No scratch Docket window remained. No test agents were started. Finished command terminals: `t3px`, `t3q1`, `t3q3`, `t3q9`, `t3qd`, `t3qf`, `t3qq`, `t3qt`, `t3qx`, `t3qy`, `t3r0`, `t3r4`, `t3r7`, `t3r8`, `t3rd`, `t3rg`, `t3rm`, `t3rq`, `t3rr`, `t3rs`.

## Review notes

- **Standards — ready.** The first gate flagged unchecked indexing, dropped parse errors, pixel negation and the length of the renderer. Fixed at `ce8e59ad` using checked access, the existing timestamp error pattern and separate withdrawn disclosure styling. No exceptions or lint-policy edits. Declined unrelated renderer refactors.
- **Spec — ready.** The row stays flat; column continuity is restored compared with the approved mockups, at the cost of wrapping the long title. Proximity pairs the broad filters and keeps Recommended beside its option. Typography and density stay at list scale, neutral theme pills retain contrast, and the chevron changes direction without a new button or answer action. The native test opened evidence and returned to the expanded row. The unselected suggestion to remove the All count remains out of scope. No brand lens applied to this change.
- **Risk — ready.** The change is confined to window rendering and in-memory list position. Ordinary rows still use their existing detail route; variable row heights don't discard the visible offset on the tested reload/history paths. No format, public API, configuration or record changes. Dedicated Answered drag-autoscroll and screen-reader announcements were not separately exercised.
- **Open scope:** The Waiting for evidence section keeps its prior placement and rendering; there is no new dedicated fixture for it. All-project chooser and rich design-evidence layouts were not redesigned or visually checked. No build work remains in the approved Ledger scope.

## Final gate

Integration merge check: already up to date with cached `origin/feat/docket-dnc.37.3-split-desk` at `9d4c274f`. Ran from `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.27 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

This is the one recorded command, run in `~/dev/utils/ledger`. Exit 0 at `ce8e59adf1639707c35bf4704e19010b8e272fdc`; `gates.json` pins both the head and the integration tip.

```text
check_gate docket-xg4.27: ok
gates feat/docket-xg4.27-withdrawn-ledger: ok
```

The earlier lint failure is retained in `gate-fail-1.log`; the pinned gate above reran all checks after the fix.

## Try it

In the native Docket window after the coordinator installs this head, choose a project with a withdrawn question. In **Answered → All**, find its muted row among the answers. Click it to see its options and evidence, then click **Withdrawn** to see only withdrawn history. The Answered tab count should not change.

To try it with fictional data without installing or using real records, run the native fixture replay:

```sh
cd ~/dev/utils/ledger
shots=$(mktemp -d)
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 DOCKET_LEDGER_SHOTS="$shots" /usr/sbin/mise exec -- cargo test -p docket-window --locked capture_withdrawn_ledger
printf 'Captures: %s\n' "$shots"
```

The fixture seeds its own temporary checkout and writes PNGs at both approved widths. Docket is not registered with devserve, and the brief calls for no browser checks: there is no preview unit, owner, URL, database, walkthrough JSON or video.

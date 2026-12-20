# docket-xg4.24: Local ticket status

Local List, Board lanes, focused Graph, Timeline, and the ticket reader use **Blocked, Ready, Building, Stalled, Done** for ordinary tickets. A claim with no running build uses the chosen Pause bars. The reader uses the same badges in Waiting on, Unblocks, and the aligned Children column, without grouping the children by status.

`docket_core::graph::display_state` derives the five states. A closed ticket wins over a live build, a live build wins over a stalled claim, and a stalled claim wins over an open dependency. If Herdr cannot be observed, the window keeps its prior fallback rather than inferring a stall. The CLI and Far snapshots keep their legacy projection.

## Evidence

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc c738dcc1fbb12765b8933d48cb287f644e1a096a

| Approved change | Before | After |
| --- | --- | --- |
| Pause bars: List row and filter | [1198 px](evidence/9d4c-before-focus/list/1198.png) | [1198 px](evidence/9d4c-after-focus/list/1198.png) |
| Pause bars: Board card and lane | [1198 px](evidence/9d4c-before-focus/board/1198.png) | [1198 px](evidence/9d4c-after-focus/board/1198.png) |
| Pause bars: Graph node, toolbar, and legend | [1198 px](evidence/9d4c-before-focus/graph/1198.png) | [1198 px](evidence/9d4c-after-focus/graph/1198.png) |
| Pause bars: Timeline rows | [1198 px](evidence/9d4c-before-focus/timeline/1198.png) | [1198 px](evidence/9d4c-after-focus/timeline/1198.png) |
| Pause bars: Ticket reader and relation badge | [658 px](evidence/9d4c-before/reader-state/658.png) | [658 px](evidence/9d4c-after/reader-state/658.png) |
| Row badges: Epic Children | [658 px](evidence/9d4c-before/reader-children/658.png) | [658 px](evidence/9d4c-after/reader-children/658.png) |

The four `9d4c-*` folders contain 18 matched pairs at 658 or 1198 px wide and 900 px high. The before build used a `git archive` of the pinned integration tip with only the shared rendered test fixture imported. Both builds used the same fictional Atlas tickets. The fixture supplies live ticket IDs without connecting to Herdr, so the footer is not evidence of stalled-count parity.

Compared with the picks, the bars stay distinct from Ready's ring and Done's dot at both widths. The sampled Stalled ink has contrast of 6.12:1 on the List and reader fills and 8.54:1 against the Graph card. Compact Graph counts retain the label in their tooltip and accessibility name. The Children badges share a left edge (continuity) and all seven children and Documents fit at 658 px. The Board keeps the existing **Hide Done** active styling and its blocker notes. Longer IDs wrap instead of truncating. No light-theme or native accessibility inspection was run.

## Review notes

**Standards.** Reviewed the feature diff against `7a8bc2ed66e4879d6cd71d016e8c9fdc9365f30e`, then rechecked the final merge. One projection serves the pictured views and the shared theme helper owns the marks and ink. Fixed the compact List and Graph rails and retained full Board IDs. No new lint exceptions or state transitions. No open Critical or Important finding in the agreed scope.

**Spec.** The rendered Atlas tests check all five words, the pause pixels, order in the List filters, Board lanes, Graph toolbar and legend, and Timeline, and the Children badge column. Before the change, the graph mark test saw zero pause bars, and the List, Timeline, and reader checks found the old wording. The full gate caught long Board IDs losing text; `card_geometry` passed after restoring wrapping. A separate rendered test caught Timeline adding previously hidden closed epics; it now shows Done tickets without those epics.

The coordinator deferred the following acceptance checks to the next design round (`docket-xg4.37`). This build does not relabel **Ready** to **Mergeable** in the All projects PR bar or add epic progress and conditional Blocked. Epic metadata can still use legacy words. Machines and Far views and the operational footer/Stuck ledger are unchanged, so the footer count need not equal Local Stalled. The legacy epic map and parked labels also remain. Board slot waits and stopped, unclaimed turns keep their existing lanes, and review retains its existing treatment. The pictured fixture contains none of those exceptions. Graph cards keep their existing approval and review text when a label would compete for ID space; the status mark still identifies the state.

**Risk.** No ticket file, wire format, or stored status changed. `State::Stalled` is a new Rust enum variant, but the CLI and remote callers do not opt in to the new projection. The final-HEAD `local_status_precedence_keeps_cli_lane_contract` test checked all five local lanes and the four legacy lanes with the same inputs. Existing pickup, ended-turn, reader, and geometry tests passed after the last merge. Timeline now draws completed tickets as well as open ones. Responsiveness on a large completed history was not measured.

## Gate and commits

From `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.24 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The recorded command list has one entry: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. It exited 0 at `c0977abc62fcebb7459f150025b5ae3b55ce534a` against integration tip `3dc6286fabc6f51c23a8a45165990188bb841be5`. [Gate receipt](gates.json). The wrapper printed:

```text
check_gate docket-xg4.24: ok
gates feat/docket-xg4.24-status-vocabulary: ok
```

The first run failed `card_geometry` ([log](gate-fail-1.log)). I stopped the next run while it was still waiting for a slot to add the closed-epic regression check. The successful run includes both fixes.

Per coordinator direction, I merged `9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc` once after the full gate. The merge was clean. The final `c738dcc1fbb12765b8933d48cb287f644e1a096a` has focused verification, not a second full-gate receipt. On this HEAD:

- `cargo test -p docket-window --locked --lib status_vocabulary`: 8 passed with capture on. The focused-width capture passed separately.
- The rendered `card_geometry`, `graph_control_geometry`, `graph_nodes_always_show_ticket_id_when_zoomed_out`, `rail_keyboard`, `painted_days_match_the_facts`, `ticket_filter_clicks`, `partial_blockers_owner_hold_and_unavailable_foreign_blocker`, `ended_turn_on_go_and_board`, and `pickup_rows` filters ran 10 tests. All passed.
- `cargo test -p docket-core --locked --lib local_status_precedence_keeps_cli_lane_contract`: 1 passed.
- `cargo fmt --all --check` and `git diff --check 7a8bc2ed66e4879d6cd71d016e8c9fdc9365f30e...HEAD` passed. Offline `docket check` returned `valid: true`, zero errors, and five warnings in the main checkout. The build tree is clean.

Feature commits: `fba32a37` (Local vocabulary), `973f9e37` (full Board IDs), and `c0977abc` (keep closed epics out of Timeline). The coordinator owns publication; nothing was pushed or installed by this build. No browser, agent test sessions, or scratch compositor windows were started. The final gate ran in Herdr `t3kf`; the pinned tests and captures ran in `t3nb`. Both exited.

## Try it

From `~/dev/utils/statusvocab`, render the Atlas fixture without taking focus:

```sh
shots=$(mktemp -d)
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 DOCKET_STATUS_SHOTS="$shots" /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib status_vocabulary
printf '%s\n' "$shots"
```

Open `list/658.png` and `reader-children/658.png` from the printed directory. The Atlas walkthrough ticket has two bars and reads **Stalled** in both. Its epic has one list with a badge for every child. No preview unit, database, browser walkthrough JSON, or recording applies to this native window fixture.

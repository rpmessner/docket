# docket-4kb.10 · Ledger

Built on `feat/docket-4kb.10-ledger`, clean at `da45a1db9799ea8a6ac0ad1ff7f726c9833fe4fe`. Commits: `8d966fc` core projection, `2c50a01` window and input tests, `e2e8b9a` merge of integration `6044963` (panels), `da45a1d` inner-width budget, measurements and epic control scope. No push, PR, install, ticket close, desktop windows, child agents or scratch terminals.

## What changed

- Work approvals has one decision group and one Approved total. Waiting on you links to the actual question, design, step or pull. In hand discloses titles, hold details and withdrawal controls in place. Dependants share an expandable line. Stuck retains core's explanation and eligible actions. Build locks still explain why. New rows use the Backlog action path including atomic epic approval; click a title for the reader. Existing ready/batch and incomplete-proposal handling remains available.
- `docket_core::stalled::ledger` projects the observation for display. Missing mockups are quiet: **Mockups not started** when idle, **Mockups being prepared** for running/held design work. Only pending options get **View options**. The serialized account and pickup wire remain independent, so the existing footer/CLI stalled count can still include idle design work.
- `go.rs` changed the single receipt to a five-entry queue with stable keys and checkout checks. Undo targets one saved edit; evicting the oldest does not revert it. Removed the temporary duplicate inline approved row. The common receipt row and Rail Undo are used for Go, reader Go feedback and Backlog, including park and epic feedback. Park/epic still use their existing asynchronous slots, not a new persistence format. Other Backlog rows are unchanged. Timeline (`timeline/triage.rs`, docket-4kb.19) and Graph (`graph/batch.rs`) should adopt the shared receipt in their own rounds, as agreed with t1fx.

## Evidence

Captured: 604496354c97b0652ff5667eef25360787e9fac1 da45a1db9799ea8a6ac0ad1ff7f726c9833fe4fe

Whole-window offscreen GPUI pairs in `/home/rpmessner/dev/utils/docket/builds/docket-4kb.10/evidence/`:

- `go-narrow/{before,after}.png` — 960×1810, minimum 288 px inside the frame.
- `go-658/{before,after}.png` — 672×1430, 658 px inside.
- `go-1198/{before,after}.png` — 1758×1358, 1198 px inside.

Local Backlog comparison only: `/home/rpmessner/dev/utils/docket-ledger/.pi/ledger-backlog-local/{before,after}.png` (672×1430). The bare text and adjacent filled Undo became a full-width quiet strip with check icon, muted text and right-aligned outlined Undo; content below moves down 4 px.

Retook both sides after the panels merge. Before used an archive of the integration source plus only the input-test harness, after the product branch. Same scratch data and actions: approve 38.4, keep 42.7, three undecided tickets, one finished epic, 30 approved = 4 owner + 24 in hand (including 17 dependants) + 2 stuck. The fixture uses a stubbed pull and real local question/step records. After capturing the base I cleared this checkout's core/window build outputs to prevent reuse across the two source trees.

### Visible differences from the pick

- All sizes: merged header, pane and footer frames, insets, active outline and wider divider. The project/Decisions count is 7 rather than 6, with a real PR badge of 1 and narrow hidden-tab count 4 rather than 3. The Work approvals badge remains 3; closing the epic makes the decision heading count 4. The second real receipt says “Kept docket-dnc.42.7 in Backlog” rather than the simulated “Moved … to Backlog”. Rail buttons have slightly wider padding and different corner radii; strip, count pills, muted ink, header spacing and row heights differ slightly. The real stalled reasons include “held over an hour without a wait target:” before the fixture explanations.
- Narrow: same stacked arrangement, less inner room, different line breaks (third new title and stuck explanations), less blank space above the footer. The split List uses the merged filters and Backlog count, 41 rather than 40 tickets including the kept ticket, and the design title without a duplicate status prefix. Inset/list width changes which text truncates and where the last visible row falls.
- 658 and 1198: followed the written decision to lead with title and align numbers/actions on the right, rather than the pictures' left number column. Quiet rows lead with state, then summary and right-hand ID. At 658 the new and epic titles wrap more and the summaries ellipsize at different words; at 1198 the summaries fit. The wider split List has the same fixture/filter differences as narrow.

## Review and verification

Reviewed in-session against `3bc6d6b97ec2b226d39d84adce152c8cbb89ff7c` and isolated the Ledger diff against merged `6044963`.

1. Standards: fixed lint findings, kept disclosure on the existing FSM and record changes on the existing persistence paths. Reused `decision_width()` rather than deriving the inner width from the outer split. No protected changes or lint exceptions.
2. Spec: fixed the old jump/duplicate heading and mixed Undo controls, retained owner trial actions and scoped Rail epic buttons to the approvals pane rather than altering Board/Graph buttons. The first grouping test failed on the old screen. `ledger_groups`, `ledger_links`, `ledger_text_stays_in_its_cell` pass. The measuring test checks 160-character titles, IDs including `docket-dnc.37.17`, text positions and disjoint action/cell bounds on new, owner and stuck rows at all three widths. Inspected quiet-summary ellipses in the captures. No open Critical or Important findings.
3. Risk: level 4 proof through the actual core and window tests: `idle_design_is_quiet_without_rewriting_the_account ... ok`, `design_pickup_rows ... ok`, `ledger_independent_undo ... ok`, `ledger_cap_forgets_without_reverting ... ok`. These pin the raw stalled/needs_design results and reload the scratch repo after Undo/eviction. Core gains a display API only; no changed CLI, wire types, persisted records, shared config or worker scheduling. Cheapest recheck: `cargo test -p docket-window --locked -- ledger:: design_pickup_rows`.

UX critique: affordance — primary/secondary distinction, link underlines and disclosure chevrons pass; title-to-reader remains a secondary hover affordance. Information density — action priority and progressive disclosure pass; fixed uneven number alignment with a dedicated action column, and stretched the initially centered Backlog receipt to the row width. No visible edge clipping in the final pictures. Brand lens skipped (no project mood/voice/tokens file).

The pre-merge gate was interrupted when the integration base changed. **Final `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited 0** after the merge. Log: `/tmp/ledger-final-gate.log`. Window 509 passed, 0 failed. Workspace fmt, clippy, tests and deny passed. CLI fixture diagnostics included missing evidence/recommendation; no compiler warning failures. Final output:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (887 tests, 0 expectations)
Ran 10 tests in 0.238s
OK
```

`git diff --check` clean. Main `docket check` valid, no errors; unrelated idle claim warning for docket-4bo.13.

## Not verified

No live desktop session, real forge/Herdr delivery, alternate themes or macOS visual check. Layout measurements cover the named cells, not every possible text string or translated font. No browser checks: this is native GPUI, not a web preview. No devserve unit, owner, URL, database seed, walkthrough JSON or recording applies.

## Try it

After coordinator install, open Decisions → Work approvals. Compare the single Approved count with the three groups. Expand an In hand row or a waiting-on dependency; it should open in place, not scroll away. Follow an owner link to its item. On scratch tickets, approve one and keep another in Backlog, then undo the first: the second should stay kept. To inspect without touching records, use the three `after.png` files above or run `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 cargo test -p docket-window --locked ledger::` in this checkout. The tests seed and discard their own repositories.

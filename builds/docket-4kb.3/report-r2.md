# docket-4kb.3 — Graph breadcrumb

Built the owner's Breadcrumb pick. Epic map links back to the map. The heading uses the remaining width, breaks at a word where possible, and shows the full text on hover. The compact copy-number control appears on hover or focus. Selecting a ticket still shows its number and title.

The counter opens the category's epic menu. It marks the current epic and shows each number, title and Building, Ready and Blocked counts. The arrows stop at the ends. A lone epic gets disabled arrows and an explanation in the menu. Zoom buttons use the existing camera step and stop at 25% and 300%. The percentage and scan icon reset the view. The map filters, batch actions, graph drawing and legend are unchanged.

Branch `feat/docket-4kb.3-graph-breadcrumb`, clean. Commits: `06a7e61` controls and tests, `4db10e9` merge panels, `bb9d674` framed layout and tab order, `cd94a22` run captures in the suite, `5efb7a1` merge ledger. No push, PR or ticket close.

## Evidence

Captured: 2fd6f308348f421de606d9f0131b70f93299d91e 5efb7a1089122ccc3d58a8a18ab8b2fc8e515516

- `builds/docket-4kb.3/evidence/graph-658/{before,after}.png` — 658×760, one row with compact counts.
- `builds/docket-4kb.3/evidence/graph-1198/{before,after}.png` — 1198×760, full title and labelled counts.
- Open menus, local only: `/home/rpmessner/dev/utils/docket-breadcrumb/.pi/ledger/graph-658/menu.png` and `/home/rpmessner/dev/utils/docket-breadcrumb/.pi/ledger/graph-1198/menu.png`.

Both pairs are whole-window GPUI captures with the same six synthetic epics and 30 children, on docket-dnc.37, second of six. Before used the integration source archive with only the test fixture added. After used the merged build. Verified both pairs byte-for-byte against their source captures.

### Differences from the pick

Before the panels merge both control strips matched the pick exactly (ImageMagick AE 0). The final pictures include the integration branch's framed header, active pane and footer, with rounded 1px borders, 6px outer insets and gaps. At both widths the header contents move inward 7px and down 6px; tabs, controls and approval row move down 13px; the approval button and left tabs move right 7px. The legend moves up 13px and inward 7px, and the footer contents move inward 7px and up 6px. At 658 the controls retain the picked x positions and “Keep decision…”. At 1198 Show decisions moves left 7px, the path shifts right 7px and the chips and controls shift left 7px. The full title still fits. The building pulse and moving edge dots are at different animation phases. No other visible differences found.

UX critique: typography and affordance pass in the closed and open captures. The number and title occupy separate lines in the menu, checks distinguish the current epic from the highlighted choice, and the compact chips have distinct glyphs. Fixed a 1px title-cell overrun by measuring a 20px line box. No brand documents found.

## Review

Reviewed in-session against `3bc6d6b97ec2b226d39d84adce152c8cbb89ff7c`, separating the two integration merges with `git diff 2fd6f30...HEAD`.

### Standards — ready

Fixed the initial ad hoc jump state handling by using the existing menu machine (`graph/breadcrumb/jump.rs:13`). Removed the ignored capture test after the text guard rejected it; the test now renders into a temporary directory by default. No lint exceptions or shared kit edits. The row and panel constructors in `jump.rs:172,222` are separate from the trigger and keyboard handling for the forthcoming kit helpers. The row needs to retain its two-line label and counts. No open findings.

### Spec — ready

Fixed lost keyboard focus when the final arrow becomes disabled. Verified pointer choice, Shift-Tab and Space, Escape and Enter, arrow navigation, scrolling to the 18th row, category boundaries, single-epic messaging, copy number, and camera zoom and pan equality with a centred wheel event. Geometry tests exercise 480, 548, 550 (536px inner minimum split equivalent), 658 and 1198 with 160-character names and docket-dnc.37.17. No open findings.

### Risk — ready

The first gate caught the new controls taking the approval action's first Tab. Grouping the controls after that action restored the original shortcut without touching `graph/batch.rs`. `graph_batch`, `history_restores_map_scroll_and_graph_camera` and the category tests passed on the merged build. The menu uses the same peer iterator as the counter and arrows, checks the chosen ID and uses the existing epic-open transition. No persistence, wire, public API, configuration or concurrency changes. No open findings. Declined to judge unrelated panels and ledger implementation details.

## Verification

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited 0 on `5efb7a1`. Log: `.pi/gate-5efb7a1.log`. The CLI fixture emitted missing evidence/recommendation warnings; no compiler warnings. Focused tests: 11 passed. Final gate excerpts:

```text
test result: ok. 515 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 184.80s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (893 tests, 0 expectations)
Ran 10 tests in 0.731s
OK
```

`docket check` in the main checkout: valid, no errors; unrelated docket-4bo.13 warning. No scratch terminals or desktop windows started. The earlier restore refusal was reported to t1fx and retained in `.pi/refusal.md`; no restore was retried.

## Not verified

No live desktop, screen reader or macOS run. Only native offscreen captures and simulated GPUI input. No outstanding build work; publication and owner verification belong to the coordinator.

## Try it

In Tickets → Graph, open an epic with peers. Click the counter, move with the arrows and press Enter. Reopen it, press Escape, then Space: the menu should reopen on the same epic. Try the end arrows, hover a clipped name, zoom and drag, then click the percentage to fit again. At 658px the controls should stay on one line. Epic map should return to the filters.

This is a native GPUI window. Browser preview unit, URL, database seed, walkthrough JSON, recording and video do not apply. To reproduce offscreen shots from this worktree, set `DOCKET_GRAPH_SHOTS` to a fresh output directory and run `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 cargo test -p docket-window --locked graph_capture`.

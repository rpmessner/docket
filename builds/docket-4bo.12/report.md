# docket-4bo.12 — far pull cards and Send back

Ready for coordinator review at `88690dc8212e9eeb4a42d5842a3edea90fd05c65` on `feat/docket-4bo.12-far-pull-approvals`. Not installed, pushed or trialled on a real machine. No child terminals, agents, preview or windows left running. The pre-existing modification to `tickets/docket-4bo.12.md` remains unstaged.

Design: docket-4bo.12 docket-q-94cc5192724603a6 924b941314714ca814fa4fc325e17bc7f0209541a2bb5825b41afc6f61269704 Read-only card, pictures on demand.

Visual change: docket-4bo.12/narrow: at 658 pixels the far pull list now shows the reviewed head, conflict status, changed files and a Load image control.

Visual change: docket-4bo.12/wide: at 1198 pixels the same details appear in the full-width card.

Visual change: docket-4bo.12/load-picture: the picture appears in the card after Load image is clicked.

Visual change: docket-4bo.12/older-docket: an older far row without the v1 marker now shows Approval unknown instead of Approved.

| Change | Before | After |
| --- | --- | --- |
| docket-4bo.12/narrow | ![before](evidence/narrow/narrow-before.png) | ![after](evidence/narrow/narrow-after.png) |
| docket-4bo.12/wide | ![before](evidence/wide/wide-before.png) | ![after](evidence/wide/wide-after.png) |
| docket-4bo.12/load-picture | ![before](evidence/load-picture/load-picture-before.png) | ![after](evidence/load-picture/load-picture-after.png) |
| docket-4bo.12/older-docket | ![before](evidence/older-docket/older-docket-before.png) | ![after](evidence/older-docket/older-docket-after.png) |

All eight images are native GPUI offscreen captures at 2×. For older-docket, the same 658-pixel `older_docket_pair` test passed in isolated source snapshots of `8dc1f5a` and `88690dc`. Both deserialized the same `approved:true` row without `approval_version`. The captures show “Approved on work_mac” → “Approval unknown on work_mac”. Only test harnesses in ignored `target/4bo12-legacy-{before,after}` changed for this evidence; the gated branch tree and head did not change.

Trust decision docket-q-1b583f2a2b3d15ba: **C now, build B later**. Approve stays in the window running on work_mac. Paired proof is deferred to docket-vbl. No approval writer, approval copy, guard change or GitHub review. `--owner` alone cannot prove a window click. Updated both specs. [Design and actual before/after captures](design.html): all 16 PNG references resolve. Removed the live approval and approval receipt studies.

## Changes

- `ff1609d`, `262fc61`: v1 store verdict, old far rows without a marker read as unknown, revision-bound pull image lookup. Tracked and watch-only stores stay distinct. Missing/stale is not approved; unreadable or invalid is unknown.
- `ac6e8c9`: merged integration `8dc1f5a` including #179 before the final gate.
- `0eefc04`: shared far listing and Send back/retry through the existing reservation book, live open URL/head and version check, head-locked publication before far delivery. `approve_pull` refused. The image endpoint is limited to Markdown attachments and same-repository GitHub images, 4,000,000 bytes per fetch.
- `88690dc`: window details, on-demand picture and Send back controls using the existing image and action machines. No local GitHub fallback. Shared window overlaps: `machines.rs`, `machines/{decisions,transport,view,tests}.rs`, `pulls/{images,view}.rs`, `view.rs`, `input_tests/machines.rs`; new `machines/view/pull_cards.rs`.

## Try it

Native GPUI, no browser service, database, seed, walkthrough or recording. Open [design.html](design.html), then its Rendered tests links. Under `design/rendered/`, `*-pulls.png` is before, `*-pull-details.png`, `*-pull-image.png` and `*-pull-conflict.png` are after. Logical 658 and 1198 at 2×. Made-up project and PNG; the blue rectangle is the image fixture. To repeat from the build worktree:

```sh
shots=$(mktemp -d)
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 DOCKET_MACHINE_SHOTS="$shots" cargo test -p docket-window --lib --locked far_pull_card
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test -p docket-cli --no-default-features --locked --test remote far_pull
```

The first test selects work_mac → Pull requests, loads an image only after a click, shows Send back for a fix on a conflict and no Approve, disconnects, restarts the answer store and reuses the same ID only after an absent lookup. The CLI test uses temporary Git/config/data roots and fake gh. It covers both stores, legacy data, stale, invalid source, current approval, image success/stale/unoffered, changed head and version, refusal of Approve, duplicate Send back and explicit notice retry. No real far contact or real approvals. Owner trial remains with the coordinator.

## Review and verification

Reviewed against `7e7fbd33e84bcff310ca1537250123953204649d`, separating the merged integration changes via `8dc1f5a...HEAD` (20 files). No unrelated integration changes judged.

- Standards: initial gate caught host protocol in CLI. Moved it to `docket-core/src/forge.rs`; `host_protocol_stays_in_forge` and strict Clippy pass. No protected changes or lint exceptions.
- Spec: fixed the legacy-boolean compatibility gap in card and count. Removed raw standalone image Markdown when represented by the control. Tested both widths. Only the owner-approved local writer remains.
- Risk: confirmed Send back originally returned the record digest instead of the next row version. Added a failing comparison to the next snapshot and fixed it. Repeated IDs return the original outcome. A crash without durable proof stays pending, not replayed. Controlled tests do not prove real network or coordinator delivery. No outstanding Critical/Important findings for the agreed scope.

`docket check` in main: valid, no errors, 33 existing tracker warnings. `git diff --check 8dc1f5a...HEAD` clean. Final `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited **0** on `88690dc`; full log `target/4bo12-final-gate.log`. 341 window tests passed. Final output:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (627 tests, 0 expectations)
..........
Ran 10 tests in 0.270s
OK
```

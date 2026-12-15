# docket-7vd — Choose a project

All projects now shows all five Decisions tabs. Your steps, Work approvals and Answered list active projects with items, in picker order. Click a row or use Tab and Enter/Space to select that checkout on the same tab. Back or selecting All projects returns to the chooser. Questions and Pull requests retain their combined lists. Section 44 documents the change.

## Try it

After coordinator installation, select All projects → Decisions → Work approvals. Choose a project with approved work. Its existing Approved section and Move to Backlog controls are on that tab. Go Back, then try Your steps and Answered. The split should stay put. No need to actually park a ticket.

Headless replay from `/home/rpmessner/dev/utils/docket-chooseproj`: `CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=4 nice -n 19 cargo test -p docket-window --lib --locked -- choose_project owner_wait_all_projects`. Tests seed disposable local checkouts. Set DOCKET_CHOOSE_AFTER to a fresh absolute output directory for offscreen PNGs. Native GPUI; no browser preview, unit, URL, database, walkthrough or video.

## Evidence

Root: `/home/rpmessner/dev/utils/docket/builds/docket-7vd/evidence/`

| Change | Base | Final |
| --- | --- | --- |
| steps-658 | steps-658/before.png | steps-658/after.png |
| steps-1198 | steps-1198/before.png | steps-1198/after.png |
| approvals-658 | approvals-658/before.png | approvals-658/after.png |
| approvals-1198 | approvals-1198/before.png | approvals-1198/after.png |

Base 36b32670 with test fixture only: failed on missing `tab Your steps 6`. Before shows Questions for steps and Pull requests for approvals (the only two tabs, with offline pull notices on Pull requests). Same fixture, width, 820 px height and 48% wide split as final. Whole-window offscreen captures. Checked all eight visually; no overlap or clipping. ImageMagick pixel signatures unique across all eight and the four approved pictures. Largest 1198 × 820.

Differences from the chosen mockups: alpha, beta, gamma replace docket, waveform, zinnia, with their own initials and corresponding name widths and offsets. The real All projects picker now shows 9, Local shows 9+ (partial read) rather than ?, and the fixture footer adds 9 stalled. These change bar spacing. The chooser uses the pictured prompts, row layout, marks, totals and split; no other visible differences noted.

Counts: 5 + 1 open steps, 2 + 1 pending approvals = 9 (7 + 2 by project). The 9 + 1 approved items are shown but not pending. Answered has 3 + 1 historical answers. Empty projects are omitted. Tested empty panes and an approved-only checkout without a pending badge.

## Review against 36b32670b27d0f91d8d89bbf427ad718741427bb

- Standards: existing scope, navigation and answer machines remain authoritative; no parallel selected state. Fixed unnecessary pickup/slot work in `view/panes/choose.rs::choice_numbers` by counting approved tickets excluding finished epics, without constructing approval rows. No protected files changed. No open important findings.
- Spec: fixed the initial return-to-Questions behavior in `scope.rs::show_all` after a failing keyboard round-trip test. Verified click, Tab order, Enter, Space, Back, All projects and split preference. Compared the row styling with the pictures and adjusted fill, radius and chevron. No open important findings.
- Risk: the chooser binds the checkout path, not the displayed name or stale index. Targeted ShowSteps and ShowGo select the unique owning active checkout; duplicate ticket IDs stay on the chooser. Tested these routes, a named project's needs-you badge, View step from approvals and Move to Backlog in a disposable checkout. Existing combined question/pull routing, parked project and saved draft tests passed. No changes to writes, persistence, wire formats, public API, shared configuration or concurrency. No open important findings.

## Verification

`CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited 0. Full output: `/home/rpmessner/dev/utils/docket-chooseproj/.pi/gate.log`. Window tests: 454 passed, 0 failed. Final output summary:

```
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (804 tests, 0 expectations)
Ran 10 tests in 0.238s
OK
```

Main checkout `docket check`: valid, no errors, unrelated warning `docket-4bo.13: claimed, nothing running`. Git diff check and worktree clean. Fetched and merged origin/feat/docket-dnc.37.3-split-desk before final captures; already up to date.

## Not verified

No installed desktop or live Herdr check. No scratch terminals or desktop windows started. This base has no wake or `ui send` operation that opens these tabs (Go/Ungo are writes); as agreed, no new wire commands. The tests exercise existing targeted navigation directly. Coordinator owns publication, install and ticket close.

## Commits

- fcd98fe1d3936752c99c8945c32329991bc5cc90 — chooser, counts, routes, tests and spec
- 1e6d2053b33925b268482d0176faee5106263451 — count without pickup rows and match styling

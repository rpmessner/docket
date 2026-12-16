# docket-ynj — Work approvals design round

**Side keeps the most tickets in view while reading.** In the split window it keeps six complete rows visible instead of one. At 658 it works like Expand. Summary is the only option that shows what the work does before a click.

## Evidence

Complete new rows above the fold, at rest → with the first ticket open. Count includes the opened row if its whole box fits; excludes partial rows. Clicks start on Work approvals and include approval, not scrolling.

| Option | 658 × 860 | 1198 × 876 | Read full proposal and approve |
|---|---:|---:|---|
| summary | 7 → 2 | 4 → 1 | 2: Read all, Approve. The first three lines of For you take no click. |
| expand | 11 → 3 | 6 → 1 | 2: chevron, Approve |
| side | 11 → 3 | 6 → 6 | 2: chevron at 658 or title at 1198, Approve on the row |
| today | 11 → 0 | 7 → 0 | 3: title, Approval, Approve; the reader replaces the decisions list |

All three options still offer one-click approval without reading. The 1198 window divides the screen: the list gets 395 px versus 620 px at 658. In the 658 open Expand and Side pictures the fourth row's controls fit, but its bottom edge is below the fold. Wide Side shows the reader scrolled to the proposal; the unchanged reader joins the three soft quote lines into one paragraph. Inline views use the Inbox prose quote renderer with explicit line breaks.

**Measurement.** The test compared the entire hit rectangles before and after opening docket-dnc.37.17. All 18 comparisons matched (0 px displacement or resize). Approve, Keep in Backlog and Undo origins in that order:

- 658, all options: (424,234), (510,234), (571,150).
- 1198, summary: (970,235), (1056,235), (1117,107).
- 1198, expand and side: (970,242), (1056,242), (1117,107).

Approve and Keep have 10 px between hit boxes and 30 px height. Rows below an inline expansion move down; the opened row's controls and receipt stay put. Inspected all 16 at native resolution, including the revised 160-character title and 90-character epic. No overlap, clipped glyphs or escaped content. Bottom content scanlines at y=802/818 (today reader 727/743) had maximum gray 52/255 or lower. A partial next row is visible in some scroll views.

## UI design pack

Data, state and flows skipped: mockups only, no schema, approval state table or business event change. Source: `go/view.rs`, `go/new.rs`, `go/view/awaiting.rs`, `go/reader.rs` and `view/panes.rs` at de5541a. New complete rows show a preview, disclosure or reader selection. Incomplete rows retain available answers, gaps and Keep only. Existing empty, loading, error and receipt states are unchanged. No new network request.

Folder: `~/dev/utils/docket-proposalround/.pi/design/docket-ynj/`. Each change below lists **summary → expand → side → today**. Today is reference only, not a fourth proposal. All 16 distinct PNGs match the coordinator's pinned Git blobs.

### new-rows-658
Image: https://github.com/rpmessner/docket/blob/e68d0f1fda10ae7796ff5f1b68837c5a8dfbf393/docket-ynj/new-rows-658/summary.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e68d0f1fda10ae7796ff5f1b68837c5a8dfbf393/docket-ynj/new-rows-658/expand.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e68d0f1fda10ae7796ff5f1b68837c5a8dfbf393/docket-ynj/new-rows-658/side.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e68d0f1fda10ae7796ff5f1b68837c5a8dfbf393/docket-ynj/new-rows-658/today.png?raw=true

### new-rows-1198
Image: https://github.com/rpmessner/docket/blob/e68d0f1fda10ae7796ff5f1b68837c5a8dfbf393/docket-ynj/new-rows-1198/summary.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e68d0f1fda10ae7796ff5f1b68837c5a8dfbf393/docket-ynj/new-rows-1198/expand.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e68d0f1fda10ae7796ff5f1b68837c5a8dfbf393/docket-ynj/new-rows-1198/side.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e68d0f1fda10ae7796ff5f1b68837c5a8dfbf393/docket-ynj/new-rows-1198/today.png?raw=true

### new-open-658
Image: https://github.com/rpmessner/docket/blob/e68d0f1fda10ae7796ff5f1b68837c5a8dfbf393/docket-ynj/new-open-658/summary.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e68d0f1fda10ae7796ff5f1b68837c5a8dfbf393/docket-ynj/new-open-658/expand.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e68d0f1fda10ae7796ff5f1b68837c5a8dfbf393/docket-ynj/new-open-658/side.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e68d0f1fda10ae7796ff5f1b68837c5a8dfbf393/docket-ynj/new-open-658/today.png?raw=true

### new-open-1198
Image: https://github.com/rpmessner/docket/blob/e68d0f1fda10ae7796ff5f1b68837c5a8dfbf393/docket-ynj/new-open-1198/summary.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e68d0f1fda10ae7796ff5f1b68837c5a8dfbf393/docket-ynj/new-open-1198/expand.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e68d0f1fda10ae7796ff5f1b68837c5a8dfbf393/docket-ynj/new-open-1198/side.png?raw=true
Image: https://github.com/rpmessner/docket/blob/e68d0f1fda10ae7796ff5f1b68837c5a8dfbf393/docket-ynj/new-open-1198/today.png?raw=true

## Review notes

- Standards: reviewed 62f0bee8125e32312f50b0c0fbce6ee5fe8b06cc against de5541ade87c1607f078f84856a073697b4974ba. Throwaway branch only. Minor: the fixture selects layouts by string in `go/view.rs`; discard the switch rather than shipping three modes. No protected files changed.
- Spec: 12 pending (four bugs, six tasks, a Specified task and an incomplete ticket), 30 approved, six epics. Real offscreen `Request::Shot` with the capture motion guard. Buttons exercised through approval in all six proposed cases; count fell to 11. No Critical or Important findings open for the mockups.
- UX: fixed cramped Read all beside Approve (composition, affordance, severity 2) by separating them in compact rows and reserving 72 px. Used 26 px disclosure targets and kept action positions fixed (Fitts's law). Fixed partial glyphs at scroll boundaries by choosing clean capture heights. Density tradeoff above; hierarchy, typography and semantic colour have no further mockup findings. Brand lens skipped: no mood, voice or tokens document. No live keyboard or accessibility pass.
- Risk: no persistence, public API, shared config, concurrency or wire change. Scratch repositories only. Side uses a capture-only reader placement; production navigation, closing and focus restoration are not verified. No product build, push, PR or scratch terminals. Nothing on this branch should merge.

## Final checks

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 YNJ=$PWD/.pi/design/docket-ynj nice -n 19 cargo test --locked -p docket-window --lib new_decisions`: 11 passed, 0 failed, 570 filtered out. `git diff --check` clean. Main checkout `docket check`: valid, no errors, 51 unrelated warnings. No full Rust gate requested for this round. Next: owner choice on docket-q-026ec45749848dde.

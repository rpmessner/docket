# Review desk sidebar mockups

Recommend **B, Single column**. It keeps the plain Review desk heading, leaves Tickets alone, and uses the same back action at all four widths. Choose **C, Reader in main** if reviewing longer PRs and research beside the queue is worth temporarily replacing Tickets.

Design pack: `builds/docket-1ph.9/evidence/design-pack.md`. Local picture folder: `~/dev/utils/docket-1ph.9-desk-sidebar/.pi/design/docket-1ph.9`. This was a design round. No product build was installed, pushed, or proposed for merge.

## Actual pane sizes

Measured the laid-out Decision strip at the default divider. These are logical pixels inside the frame, not the PNG pixel widths or the width of an artificially enlarged right pane.

| Window | Divider x | Review desk interior |
|---:|---:|---:|
| 1198 dark | 779 | 407 |
| 1440 dark | 936 | 492 |
| 1758 dark | 1143 | 603 |
| 658 light | no divider | 644 |

## Options and change mapping

The pictured change is **Review desk at 1198 dark and 658 light**. Each 4×2 sheet reads Queue, Question, Pull request, Results. Dark is on top. Use `review-desk/before.png` once as shared Before. The filed options are Single column, Queue and item tabs, Reader in main area, and Expand in place, in that order. The full-window pictures keep the real pane sizes. Supplemental Queue and Question pictures show all four options at 1440 and 1758.

| Option and montage | Results | Queue and History | Return | Counts |
|---|---|---|---|---|
| **A. Queue / item tabs** `queue-item-tabs.png` | A conditional button above the list, not a tab. Opens the Results page. | Queue selector and History beside the heading. | Queue tab keeps the open item available. At 658, a Back button goes to the queue and Resume reopens the item. | Count on the split-mode queue tab or in the selector. Unread below the heading. |
| **B. Single column** `single-column.png` | A waiting-result row above the queue. Opens in the same column. | Selector and History beside the plain heading. | The back button above the reader restores the list. | Total or filtered count in the selector. Unread below the heading. |
| **C. Reader in main** `reader-in-main.png` | A sidebar row opens Results in the main area. At 658 it opens inside Decisions. | Selector and History stay with the list. | Back to tickets restores the main area. At 658, Back to Review desk returns to the list. | Total or filtered count in the selector. Unread below the heading. |
| **D. Expand in place** `expand-in-place.png` | The waiting-result row expands and collapses like a decision. | Compact Queues selector and History beside the heading. | Collapse the open row. The next item in the group stays visible below the reader when there is one. | The heading separates open and unread; the menu gives per-queue counts. |

A and B share the same Results reader on purpose; their Results entry points differ. No option stacks a desk tab bar beneath Tickets and Decisions. Only A shows two desk tabs, and only in a split window with a real item open.

## Review notes

- **Standards.** Compared the branch to the brief's base `4b438090dfa7922a3cd327c71baa33ab37d7cbaa`, then isolated the prototype diff from the required cached merge at `f382f2e6`. The prototype is test-only and the queue/item switch uses an exhaustive `docket_fsm` table. No Critical or Important standards findings remain. The merged branch's unrelated changes were not re-reviewed.
- **Spec.** Checked all four layouts against the notes, brief, and approved 1ph.8 pictures. The rendered review found a clipped early A header, an empty first-pass PR, and a right-facing arrow in C despite the reader opening left. All three were fixed and recaptured.
- **Risk.** No record format, persistence behavior, public API, shared configuration, or concurrent execution changed. The custom fixture uses a temporary repository and a fake `gh`. It does not access the owner's window or data.
- **Rendered critique.** A's title can repeat in the selected tab and the reader; give long tab titles ellipsis and a full label on focus. B's Back and selector both say All decisions; spell out Back to All decisions. C gives the reader 767 px at the smallest split, but it hides Tickets; preserve the ticket's focus, selection, and scroll on return. D's next-item preview uses reading height; suppress it when it squeezes the reader. The Results row's border alone is below 3:1. Its text and direction cue are visible; use the stronger existing control stroke if the border must signal clickability. The design pack has the full review and proposed placement checks.
- **Not verified.** Live keyboard traversal, screen readers, forced colors, resize with a draft, and save/refusal paths. The prototype is not a proposal to change any of them. Keep those checks for the selected option's production build.

## Evidence and checks

Throwaway HEAD `79a262680c13d57550711e718f9ee27b8dfe0687`. The brief specifies no product gate for this design round. The checks below covered the same source tree as that commit.

```sh
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 DOCKET_NEEDS_YOU_SHOTS="$PWD/.pi/design/docket-1ph.9" /usr/sbin/mise exec -- cargo test --offline --locked -p docket-window --lib sidebar_mock_pictures -- --nocapture
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 /usr/sbin/mise exec -- cargo test --offline --locked -p docket-window --lib input_tests::needs_you
nice -n 19 env MAGICK_THREAD_LIMIT=4 python3 .pi/sidebar_pack.py
/usr/sbin/mise exec -- cargo fmt --all --check
git diff --check f382f2e6...HEAD
```

- The capture run passed (1 test) and measured all four interiors. It opened the question, PR, and Results routes, and checked that narrow option screens and Results had no extra desk tabs. The separate Review desk test group passed 16 tests, with the capture fixtures inactive in that run.
- The image check found 60 native PNGs at the expected dimensions and five 4×2 sheets, with no extras. SHA-256 manifest: `.pi/sidebar-image-manifest.tsv` in the throwaway worktree. Format and whitespace checks passed.
- `docket check` in the main checkout returned `valid: true`, no errors, and existing warnings. TLC explored 36 layout states without finding a counterexample to any of the six placement invariants.
- No preview, live scratch window, or test-agent session was opened. Capture and check terminals exited: `t5hq`, `t5hz`, `t5j8`, `t5jg`, `t5jh`, `t5js`, `t5jw`, `t5k2`, `t5k3`, `t5k6`, `t5kb`. The first fixture runs failed before the final captures; their logs were retained.

## Pinned images

All 65 published PNGs match the checked local files byte for byte. In each group, Before is followed by B, A, C, and D.

### review-desk
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/review-desk/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/review-desk/single-column.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/review-desk/queue-item-tabs.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/review-desk/reader-in-main.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/review-desk/expand-in-place.png?raw=true

### 1198-dark-queue
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1198-dark-queue/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1198-dark-queue/single-column.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1198-dark-queue/queue-item-tabs.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1198-dark-queue/reader-in-main.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1198-dark-queue/expand-in-place.png?raw=true

### 1198-dark-question
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1198-dark-question/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1198-dark-question/single-column.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1198-dark-question/queue-item-tabs.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1198-dark-question/reader-in-main.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1198-dark-question/expand-in-place.png?raw=true

### 1198-dark-pull
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1198-dark-pull/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1198-dark-pull/single-column.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1198-dark-pull/queue-item-tabs.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1198-dark-pull/reader-in-main.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1198-dark-pull/expand-in-place.png?raw=true

### 1198-dark-results
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1198-dark-results/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1198-dark-results/single-column.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1198-dark-results/queue-item-tabs.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1198-dark-results/reader-in-main.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1198-dark-results/expand-in-place.png?raw=true

### 658-light-queue
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/658-light-queue/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/658-light-queue/single-column.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/658-light-queue/queue-item-tabs.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/658-light-queue/reader-in-main.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/658-light-queue/expand-in-place.png?raw=true

### 658-light-question
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/658-light-question/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/658-light-question/single-column.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/658-light-question/queue-item-tabs.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/658-light-question/reader-in-main.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/658-light-question/expand-in-place.png?raw=true

### 658-light-pull
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/658-light-pull/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/658-light-pull/single-column.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/658-light-pull/queue-item-tabs.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/658-light-pull/reader-in-main.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/658-light-pull/expand-in-place.png?raw=true

### 658-light-results
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/658-light-results/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/658-light-results/single-column.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/658-light-results/queue-item-tabs.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/658-light-results/reader-in-main.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/658-light-results/expand-in-place.png?raw=true

### 1440-dark-queue
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1440-dark-queue/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1440-dark-queue/single-column.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1440-dark-queue/queue-item-tabs.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1440-dark-queue/reader-in-main.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1440-dark-queue/expand-in-place.png?raw=true

### 1440-dark-question
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1440-dark-question/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1440-dark-question/single-column.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1440-dark-question/queue-item-tabs.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1440-dark-question/reader-in-main.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1440-dark-question/expand-in-place.png?raw=true

### 1758-dark-queue
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1758-dark-queue/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1758-dark-queue/single-column.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1758-dark-queue/queue-item-tabs.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1758-dark-queue/reader-in-main.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1758-dark-queue/expand-in-place.png?raw=true

### 1758-dark-question
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1758-dark-question/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1758-dark-question/single-column.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1758-dark-question/queue-item-tabs.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1758-dark-question/reader-in-main.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0808941c8d6d379cae4d943aab62324b00dc2385/docket-1ph.9/1758-dark-question/expand-in-place.png?raw=true

# Tests running on Home: two options

**Current main.** In Finishing up, Home says “In review” for an active test pass, a review with no start line, and a pass that has gone 48 minutes without a result. The two-hour idle review is already in Stuck.

**A · Status line only.** Put “Tests running · 12 min” on the existing card status line. Use the same size, alignment and elapsed-time format as “Building · 2 min.” An overdue pass moves to Stuck and says “No test result after 45 min.”

**B · Status line with a dot.** Use the same wording and placement, with a small blue dot before “Tests running.” The dot is static and has no action. It marks activity, not progress toward completion.

**Pick A.** The words and elapsed time are readable with the Review desk open, and they line up with “In review” on the next card. B is slightly easier to spot, but the dot repeats the shape and color of the Finishing up marker and indents just one status line. Keep the stronger visual treatment for Stuck, where attention is needed.

| Change | Current main | A | B |
| --- | --- | --- | --- |
| `docket-boo.11/wide` · Home at 1600 × 1000. Compare Finishing up with Stuck. | [Main](design/before-wide.png) | [Status line](design/A-wide.png) | [Status line with dot](design/B-wide.png) |
| `docket-boo.11/narrow` · Home at 70% of 1280 × 760, with Review desk open. | [Main](design/before-narrow.png) | [Status line](design/A-narrow.png) | [Status line with dot](design/B-narrow.png) |

All six pictures use normal release builds from upstream main `404e9d7f` and the prototype based on it. Each uses the same dark theme and fictional Harbor data in private Sway, with isolated Herdr and forge stubs. A and B differ only on the active test status line. Both versions fit without truncation or a new card row.

| Ticket check | What the pictures show and what to check in the build |
| --- | --- |
| A running pass stays out of Stuck; a start with no result after 45 minutes goes to Stuck. | “Test the tide alerts” is in Finishing up at 12 min. “Check the berth display” is in Stuck at 48 min without a result. In the build, replay the agreed `check-start` gate event and check the 45-minute boundary. The next gate `pass` or `fail` row for the same `head` ends the running status. A different head does not match; publish and regate use the merge commit's head. |
| Records with no start line still say “In review.” | “Review the ferry map” stays in Finishing up with “In review” in all six pictures. In the build, read a legacy loop record without a start line. |
| Review with nothing recorded for two hours is Stuck, but not while a pass runs. | “Review the radio checklist” has been idle for 128 min with no agent or pass. It is in Stuck, while “Test the tide alerts” started review 129 min ago and is now testing. In the build, use a controlled clock to check the two-hour boundary from the newest build-record line. |

The prototype stages these outcomes for the pictures. It does not read or match gate events, run tests, or verify either timeout boundary.

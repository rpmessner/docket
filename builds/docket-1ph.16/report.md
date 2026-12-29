# docket-1ph.16 design round (draft, no Image: lines yet)

Prototype commit `c0b5cba1` on `design/docket-1ph.16-answer-timeout`. Throwaway: do not merge.

Pictures: `.pi/design/docket-1ph.16/` in the build worktree. Native captures from private headless Sway with a made-up "atlas" repo, 1198 px dark and 658 px light. Each folder holds `before.png` (today) and `title-and-target.png` (proposed). Each picture is cropped to the part that changed.

## One option: `title-and-target`
No real alternative, so one option, recommended.

| Change folder | What it shows |
|---|---|
| `warning-1198-dark`, `warning-658-light` | Footer warning only (header bar dropped). Before: "Answers waiting for atlas: 1. Choose Resend in Questions." After: `"Default map layer" → docket-chat (t28)?`, naming the question by title and the terminal by name and address. At 658 px the footer fits about 44 characters, so this is the longest form that is not cut off; the full "may not have reached" sentence is cut after "docket-chat". Decision for the owner: keep the terse arrow, or accept a cut-off sentence. |
| `history-1198-dark`, `history-658-light` | Review desk, History, Answered questions, side panel only (at 658, starting below the filter chips). Before: plain row. After: the row keeps its columns (date, category, title, answer, ticket ID) and gains a line under them: `! May not have reached docket-chat (t28) · Resend · Dismiss`. The row stays 36 px. |
| `dismissed-1198-dark`, `dismissed-658-light` | The same row after Dismiss, same crop as History. Before: today's plain row. After: the row is plain again. The `!` on the project tab is outside the crops now, but it was gone in the capture and the footer warning is gone. |

## Findings
- Today a timed-out (uncertain) notice counts as undelivered. The only Resend lives on the Questions card, which is gone once answered. History has no control, so the `!` stays until the window restarts.
- The warning names the question by title because the window never shows question IDs. It names the terminal because the notice may have gone to the asking terminal rather than the coordinator.
- The footer is one truncated line at 658 px. Today's text is cut at "Choose Resend in". The new text is 44 characters and fits, so the pointer to History is not in the footer text. Clicking the footer message should open History, but that is not pictured.
- Resend and Dismiss show only for a timed-out (uncertain) send. A refused send keeps today's behaviour (still counted, still resendable from Questions).
- Not pictured: the answered question's detail view (it would need the same two actions in its action rail), and several timed-out answers at once (the footer would need a count, "2 answers may not have arrived").

## Method
`scripts/timeout_mock_capture.py` seeds the fixture (`scripts/timeout_fixture.py`), runs the window with `DOCKET_TIMEOUT_MOCK=before|after|dismissed`, and grabs frames. `scripts/timeout_mock_crop.sh` crops them. The mock lives in `crates/docket-window/src/timeout_mock.rs`. Resend and Dismiss are painted only and write nothing. `ui send questions` is overridden under the mock to land on History. No owner window was opened. No tests were required.

## Images
Image: https://github.com/rpmessner/docket/blob/b0b6fd4696ed9d9a4f0ef046ae86bf033876af71/docket-1ph.16/warning-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/b0b6fd4696ed9d9a4f0ef046ae86bf033876af71/docket-1ph.16/warning-1198-dark/title-and-target.png?raw=true
Image: https://github.com/rpmessner/docket/blob/b0b6fd4696ed9d9a4f0ef046ae86bf033876af71/docket-1ph.16/warning-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/b0b6fd4696ed9d9a4f0ef046ae86bf033876af71/docket-1ph.16/warning-658-light/title-and-target.png?raw=true
Image: https://github.com/rpmessner/docket/blob/b0b6fd4696ed9d9a4f0ef046ae86bf033876af71/docket-1ph.16/history-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/b0b6fd4696ed9d9a4f0ef046ae86bf033876af71/docket-1ph.16/history-1198-dark/title-and-target.png?raw=true
Image: https://github.com/rpmessner/docket/blob/b0b6fd4696ed9d9a4f0ef046ae86bf033876af71/docket-1ph.16/history-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/b0b6fd4696ed9d9a4f0ef046ae86bf033876af71/docket-1ph.16/history-658-light/title-and-target.png?raw=true
Image: https://github.com/rpmessner/docket/blob/b0b6fd4696ed9d9a4f0ef046ae86bf033876af71/docket-1ph.16/dismissed-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/b0b6fd4696ed9d9a4f0ef046ae86bf033876af71/docket-1ph.16/dismissed-1198-dark/title-and-target.png?raw=true
Image: https://github.com/rpmessner/docket/blob/b0b6fd4696ed9d9a4f0ef046ae86bf033876af71/docket-1ph.16/dismissed-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/b0b6fd4696ed9d9a4f0ef046ae86bf033876af71/docket-1ph.16/dismissed-658-light/title-and-target.png?raw=true

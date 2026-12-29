## Summary

When Chat about this can't bring the chat forward, the card shows one short line plus an info icon. Hovering the icon shows the real reason in a tooltip above the line. Before, the card said only a generic failure.

```diff
 issue card footer, after a failed focus
-  Could not bring the chat forward.
+  Could not bring the chat forward. ⓘ
+    tooltip (above the line), one of:
+      Herdr is still opening the chat. It had not opened the terminal after 5 seconds. Wait a moment, then press Retry chat.
+      The chat's terminal exited before Docket could bring it forward. Press Retry chat to start it again.
+      Herdr said: <its error>. Open Herdr, then press Retry chat.
```

Tickets: docket-1ph.17
Design: docket-1ph.17 docket-q-b29885a1ff9fa621 e2a2a6cc91bb9a440d7324491d43800942f6ab8dfbe1b8fbca46ae608b0a0ef5 Info icon (mockup)
Visual change: docket-1ph.17/card-1198: failed-focus line with the info icon, 1198 px
Visual change: docket-1ph.17/card-658: failed-focus line with the info icon, 658 px
Visual change: docket-1ph.17/still-opening-1198: tooltip when Herdr is still opening the chat
Visual change: docket-1ph.17/herdr-error-1198: tooltip quoting Herdr's error, 1198 px
Visual change: docket-1ph.17/herdr-error-658: tooltip quoting Herdr's error, 658 px

- `issue_chat.rs`: a failure carries `Reason { line, why }`; focus tells "still opening", "terminal exited" (`hc get` state `finished`) and a Herdr error (its JSON `error`, else stderr) apart. Retry timing is unchanged; a Herdr error is not retried.
- The icon (`Icon::Info`, lucide) appears only when there is a reason; open errors, offline and far-machine paths keep their single line.
- The tooltip uses the window's shared `Tip`, opened in a box anchored above the line, so the line and icon stay visible.

## Evidence

Tests, red before and green after:

- `issue_chat::tests`: `focus_that_times_out_while_herdr_is_still_opening_says_so`, `focus_of_an_exited_terminal_says_it_exited`, `focus_does_not_retry_a_herdr_error_and_quotes_it`, `a_focus_that_works_reports_nothing`, `focus_once_tells_an_exited_terminal_from_one_not_yet_adopted`, `focus_once_reports_what_herdr_said`
- `input_tests::chat::focus_failure_shows_a_short_line_and_the_reason_in_the_info_icon_tooltip` at 658 and 1198: short line, no icon without a reason, icon after the line, hover shows the reason, and the tooltip's bottom is above the line and icon.

Pictures are from the real `docket ui` in a private headless Sway with a made-up ticket and stub `herdr-app`/`hc`, real pointer click and hover.

Captured: 0456d745106f3dd46257d12b013cb8b2dca4ce0b 781e2cf1e82b49e7de1d3b64d88206ab1bed543a

Final gate: `scripts/gate.sh` through `closeout.py gate`, passing at 781e2cf1.

## Merge Danger

**Door:** two-way

**Blast Radius:** window

- Tooltip hover state uses one key, so two failure cards on screen at once would both open on one hover; today only one failure card shows per view.
- Tooltips don't show on keyboard focus or touch; the short line reads on its own.
- The exited reason and Herdr's real exit behaviour are covered by stub tests only.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

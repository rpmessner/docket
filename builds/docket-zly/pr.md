## Summary

A question that can only be answered in writing now shows a dimmed **Send answer** button from the start, so you can see how to finish the card. Hovering it says "Write an answer first.", and the tooltip opens above the button. Clicking it while the field is empty does nothing. Typing lights it up in the same spot, with nothing else moving. Clearing the text dims it again. Cards with their own buttons, such as Accept or a list of choices, are unchanged.

```diff
 questions/cards.rs  written_answer(Kind::Text)
-  field empty → no button (only the chat icon and ⋯)
+  field empty → Send answer, disabled style, tooltip "Write an answer first." (opens above)
   field typed → Send answer, enabled (unchanged)
```

`docs/specs/controls.md` gets a line for written-answer cards.

Tickets: docket-zly
Design: Specified: the owner described the look
Visual change: docket-zly/send-answer: a written-answer card shows Send answer dimmed while empty

## Try it

In the Review desk or on the Questions page, open a question that only takes a written answer. Send answer is at the bottom of the card, dimmed. Hover it to see "Write an answer first." above it. Type something and it lights up in place. Send it, and the answer saves.

## Evidence

Captured: 4f1725b9cc74706529515015f7b923b01a3135ab fe59b5d0cff566325324d191ff23679f321cb1ee

Made-up harbour-map question, the same data both times, normal build, 972 × 595, empty field. Only the 93 × 32 button changes.

| Change | Before | After |
| --- | --- | --- |
| docket-zly/send-answer | ![before](https://github.com/rpmessner/docket/blob/180339cef0692e119bcb47503c9f3f10c6078b3b/docket-zly/send-answer/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/180339cef0692e119bcb47503c9f3f10c6078b3b/docket-zly/send-answer/build-after.png?raw=true) |

Hovering the dimmed button, at 972 × 595 ![after](https://github.com/rpmessner/docket/blob/180339cef0692e119bcb47503c9f3f10c6078b3b/docket-zly/extras/build-after-972x595-tooltip.png?raw=true) and at 1642 × 685 ![after](https://github.com/rpmessner/docket/blob/180339cef0692e119bcb47503c9f3f10c6078b3b/docket-zly/extras/build-after-1642x685-tooltip.png?raw=true)

After typing, which looks the same as before the change: before ![before](https://github.com/rpmessner/docket/blob/180339cef0692e119bcb47503c9f3f10c6078b3b/docket-zly/extras/build-before-972x595-typed.png?raw=true) and after ![after](https://github.com/rpmessner/docket/blob/180339cef0692e119bcb47503c9f3f10c6078b3b/docket-zly/extras/build-after-972x595-typed.png?raw=true)

At 1642 × 685, empty: before ![before](https://github.com/rpmessner/docket/blob/180339cef0692e119bcb47503c9f3f10c6078b3b/docket-zly/extras/build-before-1642x685-empty.png?raw=true) and after ![after](https://github.com/rpmessner/docket/blob/180339cef0692e119bcb47503c9f3f10c6078b3b/docket-zly/extras/build-after-1642x685-empty.png?raw=true)

On the Questions page, empty ![after](https://github.com/rpmessner/docket/blob/180339cef0692e119bcb47503c9f3f10c6078b3b/docket-zly/extras/build-after-standalone-empty.png?raw=true) and typed ![after](https://github.com/rpmessner/docket/blob/180339cef0692e119bcb47503c9f3f10c6078b3b/docket-zly/extras/build-after-standalone-typed.png?raw=true)

- The new window test failed with `missing Send answer` on main, and the tooltip check failed with `tooltip overlaps Send answer` before the placement fix. Both pass now, along with all seven answer-card tests.
- In a scratch window, an empty click left the question open, and sending from the Questions page saved the exact text.
- At bf4d02ea (before the tooltip fix), these passed with a private empty data folder:
  - formatting and clippy with warnings denied;
  - the no-desktop and desktop builds;
  - `cargo deny --locked check`, lint floor, text guard, the script and Mac tests, and `docket check`.
- The workspace tests had one failure, main's known `owner_unfixable_picture_offers_send_back` (docket-4u1).
- At fe59b5d0, the focused tests, the desktop build, formatting and `docket check` pass. The full gate was not rerun after the tooltip fix.

## Merge Danger

**Door:** two-way.

**Blast Radius:** small. Written-answer question cards only.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

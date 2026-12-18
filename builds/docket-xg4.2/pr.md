## Summary

Two scroll areas had no bottom padding, so at the end of the scroll their last line sat against the bar below them. Both now use the same 16px the ticket reader already has.

```diff
 evidence.rs  render_page          # drawer evidence view, Decisions evidence preview, step document preview
+  .pb_4()
 view/messages/reader.rs  message content stack
+  .pb_4()
```

The ticket reader and build documents (brief.md, report.md) already had this padding. The clipped lines in critique captures 10 and 11 were taken partway through a scroll, which padding can't change. The scroll cue that addresses that is docket-xg4.5.

## Try it

Open a ticket's linked document (any non-build path such as a spec), and scroll to the end: the last line sits clear of the back/close bar. Open an inbox message long enough to scroll, expand it and scroll to the end: "Show less" sits clear of Mark unread / Dismiss / Save.

## Evidence

Made-up data, 658 wide, scrolled to the end.

| Before | After |
| --- | --- |
| ![before](https://github.com/rpmessner/docket/blob/dc6778d4d838d06d495fa0bf7f27bd73c1d81453/docket-xg4.2/evidence-658/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/dc6778d4d838d06d495fa0bf7f27bd73c1d81453/docket-xg4.2/evidence-658/after.png?raw=true) |
| ![before](https://github.com/rpmessner/docket/blob/dc6778d4d838d06d495fa0bf7f27bd73c1d81453/docket-xg4.2/message-658/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/dc6778d4d838d06d495fa0bf7f27bd73c1d81453/docket-xg4.2/message-658/after.png?raw=true) |

Top: linked evidence document; the final line moves up clear of the document bar. Bottom: inbox message reader.

Tests (`input_tests/scroll_padding.rs`), at 658 and 1198:
- `reader_and_document_scroll_clear_fixed_bottom_bars`: ticket reader, brief.md drawer, linked evidence document
- `message_reader_scroll_clears_action_bar`
- `remote_reader_scroll_clears_approval_bar` (1198)

With the two padding lines reverted, the evidence and message tests fail; with them, all pass. Full gate passed at the branch head.

**Not verified:** a collapsed message also gets the padding under "Read full message"; not captured.

## Merge Danger

**Door:** two-way

**Blast Radius:** small. 16px more space at the end of two scroll areas.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

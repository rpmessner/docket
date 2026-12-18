## Summary

Tickets: docket-xg4.4
Design: docket-xg4.4 docket-q-847b0d2128714e91 cd55ace4098f3bb5d1b901d411b00225aaa8a1af9e678d4393b48d0ee22e7b8a Single row
Visual change: docket-xg4.4/1198-dark: a document opens under one top header row (back, ticket / file, close) and the bottom dock is gone; 1198 dark.
Visual change: docket-xg4.4/1198-light: the same at 1198 light.
Visual change: docket-xg4.4/658-dark: the same at 658 dark; the Tickets tab bar hides while reading.
Visual change: docket-xg4.4/658-light: the same at 658 light.

```diff
 reading a document
-  tab bar
-  file name heading + rule
-  body
-  bottom dock: [<] ticket-id [x]
+  sticky top header: [<] ticket-id / file-name            [x]   (same place as the ticket reader's)
+  body
```

The tab bar hides while reading a document, as it does for the ticket reader. The ticket ID and the back arrow return to the ticket; a long file name truncates with a tooltip; the header's bottom border turns accent once you scroll.

## Evidence

Captured: 20a275bb2f500a0759ac8e7eacf4417d186e349e 78f4ab03b9af6568ac60d5d73209c86db452a6d8

Made-up data (alpha, docket-dnc.37.17, brief.md), 658 and 1198, dark and light.

- Window tests: `dock_contains_caption_and_tools` (header order, no dock at 658 and 1198), new `document_header_bookends_scroll_and_back_navigation` (same header and Close bounds as the ticket reader, tab bars hidden, border colour on scroll, back navigation, long-name truncation) and `missing_document_keeps_top_header_controls`; `reader_and_document_scroll_clear_fixed_bottom_bars` updated for the removed dock.
- Full gate recorded with closeout at the head.

## Merge Danger

**Door:** two-way

**Blast Radius:** document reader

Layout only; navigation still runs through the existing navigation machine.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

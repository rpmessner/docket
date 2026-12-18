## Summary

Tickets: docket-xg4.9
Design: docket-xg4.9 docket-q-520f4db55b4544ea 6ba12db812afccd724ff6ec4eb4237a21908c77650707ff8226aadcb9c7247dc Pill by the ID
Visual change: docket-xg4.9/1198-dark-split: Split List rows show status once as a pill beside the ticket ID, per-row ✓ beside the pill on Go rows only, thin hairline row dividers, right-aligned dates, and full titles instead of truncating the longest rows.
Visual change: docket-xg4.9/1198-dark-full: Full-width dark List rows cap width at 920 px with hairline dividers so priority and dates stay near the title.
Visual change: docket-xg4.9/1198-light-full: Full-width light List rows cap width at 920 px with readable tinted status pills, dark-green Go checks on approved rows only, and subtle hairline dividers.
Visual change: docket-xg4.9/658-light-narrow: Narrow light List reclaims title width so 7 of 9 titles fit in full while keeping status pills and Go checks inline on the metadata line.

```diff
 List row
-  [status dot] title / id · epic      [Status]   [✓]  P1  Age  Changed
+  title
+  [Status pill] [✓ on Go rows] id · epic                P1  Age  Changed
+  rows capped at 920 px, 48 px tall, hairline dividers, dates right-aligned
```

The header's "Approved" legend stays. Drag-selecting row text copies without opening the row.

## Evidence

Captured: 20a275bb2f500a0759ac8e7eacf4417d186e349e 4f5174058f3538d89a5e6c25c2b614c5a38fe422

Made-up data (beacon), 658 and 1198, dark and light.

- Window tests `list_sign_geometry` and `list_sign_hover_and_navigation` updated for the new row; new `list_row_drag_selection`; `rail_measure_list` and `rail_keyboard` updated for the 48 px rows.
- Full gate recorded with closeout at the head.

## Merge Danger

**Door:** two-way

**Blast Radius:** List

Layout only; no data or behaviour changes beyond row geometry.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

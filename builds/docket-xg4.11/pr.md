## Summary

Tickets: docket-xg4.11
Design: docket-xg4.11 docket-q-729afdaed9d0788d 4fd3e19f86fef74c143292e747ba6a7e93c1570953ff35b7f98cf40054caa400 Quiet legend
Visual change: docket-xg4.11/1198-dark: List header reads "List (8) · ✓ = Approved" as a quiet key, and the search box holds its placeholder and a "/" key.
Visual change: docket-xg4.11/1198-light: the same header in light.
Visual change: docket-xg4.11/658-dark: the same header at 658 width; the search box gains the room the outside label used.
Visual change: docket-xg4.11/658-light: the same at 658 width in light.

The owner's pick, Quiet legend. "✓ Approved" looked like a filter button but did nothing, and the "/" shortcut sat outside the box as a stray slash.

```diff
 List header
-  List (8)        ✓ Approved                    Clear filters
-  Search ID or title  /  [                ]  Enter opens first · Esc clears
+  List (8) · ✓ = Approved                       Clear filters
+  [ Search ID or title                 [/] ]  Enter opens first · Esc clears
```

- The legend has no border, fill or click handler.
- The "/" key hides while the box is focused or has text; the placeholder hides once you type, and both come back on Esc or Clear filters.
- Only the List search uses the hint; every other text field is unchanged.

## Evidence

Captured: 55216cd4a2d6d4266d7ca045dde32e86126cc29e 5b7f4ff1f29e7c59c20c59a4a6235b359d8d3086

Made-up project (harbour), dark and light, 658 and 1198. The after captures match the approved pictures.

- Window tests: clicking the legend does nothing; the placeholder and "/" key sit inside the box; focus, typing, backspace, Esc and Clear filters each show or hide them as above.
- Full gate recorded with closeout at the head.

## Merge Danger

**Door:** two-way

**Blast Radius:** List header

Looks only, plus a hint layer on the List search box.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

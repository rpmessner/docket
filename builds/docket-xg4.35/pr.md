## Summary

Tickets: docket-xg4.35
Design: docket-xg4.35 docket-q-a70c8b1920956c98 892e737a0eb8e014ddbe700c9d5ba16932680c08621a139de73963c1f6685069 Copy icon
Visual change: docket-xg4.35/personal-1198-dark: waiting and sent-back cards each lose the 29 px empty band; Copy number sits in the header
Visual change: docket-xg4.35/personal-658-light: the same at 658; the review chip still wraps below the gate chip
Visual change: docket-xg4.35/minimum-pane: at the narrowest pane, Copy number becomes an icon just left of Pictures, which keeps its 16 px inset
Visual change: docket-xg4.35/copy-tooltip: hovering the icon shows "Copy number" without changing the card's height

Pull request cards left an empty band under the action row, because the hidden Copy number control still took up layout space. Cards now end 12 px after their own content, and Copy number lives in the header.

```diff
 pull request card
   header           project · #N title · [Pictures]
+                   Copy number: text button when it fits, else an icon left of Pictures
+                   (measured from the header's laid-out width; no window breakpoint)
   action row
-  [hidden Copy number still in layout]   -> 29 px empty band
+  12 px padding, then the card ends
```

The icon is a named, focusable button. Enter and Space copy the ticket number without opening the card, and hover shows "Copy number". Cards without Pictures keep their existing Copy number layout.

## Try it

After installing, open Pull requests and narrow the pane with the split. On a ticket-linked card with Pictures, the text "Copy number" turns into an icon once it no longer fits. Hover or Tab to it: Enter copies the ticket number, and the card doesn't get taller.

## Evidence

Captured: 679b574191c8939b34a607dca786712578865c73 f07b6619b3e86b00d17314a12d3fe8d12168e140

Captured in a private headless Sway with made-up projects and a stub forge, at 1198 dark and 658 light, plus the minimum pane width. All four after crops match the picked pictures exactly (`magick compare -metric AE` 0), and so do the three before crops.

- **Before:** the Pictures inset regression reproduced at a 90% split (5.5 px, not 16), and the two new render tests failed before the icon existed.
- **After:**
  - All 45 pull request button tests pass, including the seven Fitted ones. They cover switching back to text after widening, focus, Enter and Space copying, and clearance beside Pictures.
  - The gate passed at the head after main was merged.
- **Not verified:** a live forge, and a macOS window.

## Merge Danger

**Door:** two-way

**Blast Radius:** pull-request-cards

Cards get shorter, so more fit on screen; the content and actions are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

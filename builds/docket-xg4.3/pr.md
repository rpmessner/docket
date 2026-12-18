## Summary

Tickets: docket-xg4.3
Design: docket-xg4.3 docket-q-eeecbb80af497d37 c6a90f5b224217937865db6599af0f3ccc96e838e4c032db596921410f0174c8 Pill above zero
Visual change: docket-xg4.3/1198-dark: with nothing waiting the Pull requests header reads plain "Nothing waiting", no red; 1198 dark.
Visual change: docket-xg4.3/1198-light: the same at 1198 light.
Visual change: docket-xg4.3/658-dark: the same at 658 dark.
Visual change: docket-xg4.3/658-light: the same at 658 light.
Visual change: docket-xg4.3/1198-dark-one-waiting: with one waiting the count is a tinted "1 waiting" pill; 1198 dark.

```diff
 Pull requests header
-  0 waiting · read 12s ago        (red text even at zero)
+  Nothing waiting · read 12s ago  (muted text)
+  [1 waiting] · read 12s ago      (tinted pill when above zero)
```

## Evidence

Captured: 20a275bb2f500a0759ac8e7eacf4417d186e349e 8d31e2188dc19341c94a68a4f56484858476b0dc

Made-up data (harbour), 658 and 1198, dark and light, at zero and at one waiting.

- New `input_tests/zero_waiting.rs`: 3 real-render window tests checking pixels, font sizes and layout at 1198, 658 and 860 compact, dark and light, at 0 and 1 waiting, empty and stale headers, and All projects at 0, 1 and 2 waiting.
- Full gate recorded with closeout at the head.

## Merge Danger

**Door:** two-way

**Blast Radius:** Pull requests

Header text only; the count itself is unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

## Summary

Tickets: docket-xg4.35
Design: docket-xg4.35 docket-q-681db17f21d1a7b4 d2200fc7cf1f507bed090d5e0a871a330008810722f1fe53be37cb2b512f6e7f Fitted
Visual change: docket-xg4.35/per-repo-658-light: in the per-project list, cards end 12 px after their own content, with no empty band under the action row.
Visual change: docket-xg4.35/per-repo-658-dark: in the per-project list, cards end 12 px after their own content, with no empty band under the action row.
Visual change: docket-xg4.35/per-repo-1198-light: in the per-project list, cards end 12 px after their own content, with no empty band under the action row.
Visual change: docket-xg4.35/per-repo-1198-dark: in the per-project list, cards end 12 px after their own content, with no empty band under the action row.
Visual change: docket-xg4.35/per-repo-658-light-hover: in the per-project list, on hover, Copy number shows in the header without covering the title.
Visual change: docket-xg4.35/all-projects-658-light: in All projects, cards end 12 px after their own content, with no empty band under the action row.
Visual change: docket-xg4.35/all-projects-658-dark: in All projects, cards end 12 px after their own content, with no empty band under the action row.
Visual change: docket-xg4.35/all-projects-1198-light: in All projects, cards end 12 px after their own content, with no empty band under the action row.
Visual change: docket-xg4.35/all-projects-1198-dark: in All projects, cards end 12 px after their own content, with no empty band under the action row.
Visual change: docket-xg4.35/all-projects-658-dark-hover: in All projects, on hover, Copy number shows in the header without covering the title.

Pull request cards left an empty band under the action row: the hidden Copy number control still took up layout space. Cards now end after their own content, and Copy number lives in the header.

```diff
 pull request card
   header           project · #N title
+                   Copy number (right side; shows on hover or focus)
   action row
-  [hidden Copy number still in layout]   -> 29-41 px empty band
+  12 px padding, then the card ends
```

## Evidence

Made-up data, native window; 658 and 1198 wide, light and dark.

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc 270aa62a8fe949f9f692c04f73e98f243d0c5ce2

| Change | Before | After |
| --- | --- | --- |
| docket-xg4.35/per-repo-658-light | ![before](https://github.com/rpmessner/docket/blob/f5923c54a7f22789ab5d0f3bf146433705b44c0d/docket-xg4.35/per-repo-658-light/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/f5923c54a7f22789ab5d0f3bf146433705b44c0d/docket-xg4.35/per-repo-658-light/after.png?raw=true) |
| docket-xg4.35/per-repo-658-dark | ![before](https://github.com/rpmessner/docket/blob/f5923c54a7f22789ab5d0f3bf146433705b44c0d/docket-xg4.35/per-repo-658-dark/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/f5923c54a7f22789ab5d0f3bf146433705b44c0d/docket-xg4.35/per-repo-658-dark/after.png?raw=true) |
| docket-xg4.35/per-repo-1198-light | ![before](https://github.com/rpmessner/docket/blob/f5923c54a7f22789ab5d0f3bf146433705b44c0d/docket-xg4.35/per-repo-1198-light/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/f5923c54a7f22789ab5d0f3bf146433705b44c0d/docket-xg4.35/per-repo-1198-light/after.png?raw=true) |
| docket-xg4.35/per-repo-1198-dark | ![before](https://github.com/rpmessner/docket/blob/f5923c54a7f22789ab5d0f3bf146433705b44c0d/docket-xg4.35/per-repo-1198-dark/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/f5923c54a7f22789ab5d0f3bf146433705b44c0d/docket-xg4.35/per-repo-1198-dark/after.png?raw=true) |
| docket-xg4.35/per-repo-658-light-hover | ![before](https://github.com/rpmessner/docket/blob/f5923c54a7f22789ab5d0f3bf146433705b44c0d/docket-xg4.35/per-repo-658-light-hover/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/f5923c54a7f22789ab5d0f3bf146433705b44c0d/docket-xg4.35/per-repo-658-light-hover/after.png?raw=true) |
| docket-xg4.35/all-projects-658-light | ![before](https://github.com/rpmessner/docket/blob/f5923c54a7f22789ab5d0f3bf146433705b44c0d/docket-xg4.35/all-projects-658-light/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/f5923c54a7f22789ab5d0f3bf146433705b44c0d/docket-xg4.35/all-projects-658-light/after.png?raw=true) |
| docket-xg4.35/all-projects-658-dark | ![before](https://github.com/rpmessner/docket/blob/f5923c54a7f22789ab5d0f3bf146433705b44c0d/docket-xg4.35/all-projects-658-dark/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/f5923c54a7f22789ab5d0f3bf146433705b44c0d/docket-xg4.35/all-projects-658-dark/after.png?raw=true) |
| docket-xg4.35/all-projects-1198-light | ![before](https://github.com/rpmessner/docket/blob/f5923c54a7f22789ab5d0f3bf146433705b44c0d/docket-xg4.35/all-projects-1198-light/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/f5923c54a7f22789ab5d0f3bf146433705b44c0d/docket-xg4.35/all-projects-1198-light/after.png?raw=true) |
| docket-xg4.35/all-projects-1198-dark | ![before](https://github.com/rpmessner/docket/blob/f5923c54a7f22789ab5d0f3bf146433705b44c0d/docket-xg4.35/all-projects-1198-dark/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/f5923c54a7f22789ab5d0f3bf146433705b44c0d/docket-xg4.35/all-projects-1198-dark/after.png?raw=true) |
| docket-xg4.35/all-projects-658-dark-hover | ![before](https://github.com/rpmessner/docket/blob/f5923c54a7f22789ab5d0f3bf146433705b44c0d/docket-xg4.35/all-projects-658-dark-hover/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/f5923c54a7f22789ab5d0f3bf146433705b44c0d/docket-xg4.35/all-projects-658-dark-hover/after.png?raw=true) |

- **Before:** the rendered regression measured 41.5 px below the blocker note at 658 and 33.5 px above the header, against 12.
  **After:** 12 px in both places; the 5 Fitted tests and 31 pull request button tests pass, and keyboard focus still reaches Copy number.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 270aa62a on base 9d4c274f.

## Merge Danger

**Door:** two-way

**Blast Radius:** pull request cards

Layout only; what each button does is unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

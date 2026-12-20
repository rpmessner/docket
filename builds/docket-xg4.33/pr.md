## Summary

Tickets: docket-xg4.33
Design: docket-xg4.33 docket-q-5f3de3f6a96c717b 55a2596c404d8ca718a03ed1f2e9f0276238ab4f0bdb63a7a2a79f7ca41e0076 Show Done
Visual change: docket-xg4.33/done-shown-dark: with Done cards showing, Show Done is checked (dark).
Visual change: docket-xg4.33/done-hidden-dark: with Done hidden, Show Done is unchecked and Done (N) says what's hidden (dark).
Visual change: docket-xg4.33/blocked-only-dark: Blocked only uses the same checked treatment (dark).
Visual change: docket-xg4.33/done-shown-light: as done-shown-dark, in light.
Visual change: docket-xg4.33/done-hidden-light: as done-hidden-dark, in light.
Visual change: docket-xg4.33/blocked-only-light: as blocked-only-dark, in light.

The Board's Done filter said "Hide Done" and looked on while Done cards showed. It's now **Show Done**, checked exactly when Done cards show. **Blocked only** uses the same checkmark.

```diff
 Board filters
-  [Hide Done]   (highlighted while Done cards show)
+  [✓ Show Done] (checked only while Done cards show)
+  [✓ Blocked only] same treatment
   Done (N)      still shown when Done is hidden
```

## Try it

On the Board, click Show Done: the Done lane appears and the button gains its check; click again and both go.

## Evidence

Made-up data, 1198×560, from the real window in headless Sway.

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc bd4427f1d202c05ea1f19b529837b3cecf194e58

| Change | Before | After |
| --- | --- | --- |
| docket-xg4.33/done-shown-dark | ![before](https://github.com/rpmessner/docket/blob/d6e0de0c05e780ea52d75bb35c8726309ba64c6c/docket-xg4.33/done-shown-dark/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/d6e0de0c05e780ea52d75bb35c8726309ba64c6c/docket-xg4.33/done-shown-dark/after.png?raw=true) |
| docket-xg4.33/done-hidden-dark | ![before](https://github.com/rpmessner/docket/blob/d6e0de0c05e780ea52d75bb35c8726309ba64c6c/docket-xg4.33/done-hidden-dark/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/d6e0de0c05e780ea52d75bb35c8726309ba64c6c/docket-xg4.33/done-hidden-dark/after.png?raw=true) |
| docket-xg4.33/blocked-only-dark | ![before](https://github.com/rpmessner/docket/blob/d6e0de0c05e780ea52d75bb35c8726309ba64c6c/docket-xg4.33/blocked-only-dark/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/d6e0de0c05e780ea52d75bb35c8726309ba64c6c/docket-xg4.33/blocked-only-dark/after.png?raw=true) |
| docket-xg4.33/done-shown-light | ![before](https://github.com/rpmessner/docket/blob/d6e0de0c05e780ea52d75bb35c8726309ba64c6c/docket-xg4.33/done-shown-light/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/d6e0de0c05e780ea52d75bb35c8726309ba64c6c/docket-xg4.33/done-shown-light/after.png?raw=true) |
| docket-xg4.33/done-hidden-light | ![before](https://github.com/rpmessner/docket/blob/d6e0de0c05e780ea52d75bb35c8726309ba64c6c/docket-xg4.33/done-hidden-light/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/d6e0de0c05e780ea52d75bb35c8726309ba64c6c/docket-xg4.33/done-hidden-light/after.png?raw=true) |
| docket-xg4.33/blocked-only-light | ![before](https://github.com/rpmessner/docket/blob/d6e0de0c05e780ea52d75bb35c8726309ba64c6c/docket-xg4.33/blocked-only-light/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/d6e0de0c05e780ea52d75bb35c8726309ba64c6c/docket-xg4.33/blocked-only-light/after.png?raw=true) |

- **Before:** the rendered regression failed on the tip: "Done is showing, but the button says Hide Done".
  **After:** all 18 board lane tests pass; a saved "Done hidden" setting opens as Show Done unchecked.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at bd4427f1 on base 9d4c274f.

## Merge Danger

**Door:** two-way

**Blast Radius:** Board filters

Labels and check state only; the saved filter keeps its meaning.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

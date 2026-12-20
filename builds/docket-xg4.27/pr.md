## Summary

Tickets: docket-xg4.27
Design: docket-xg4.27 docket-q-fff66927cea31b30 87175d7ca91499ee6bc66494d3b4ca4874408b44096d43447cdb2df92819793b Ledger
Visual change: docket-xg4.27/compact-1198-dark: a withdrawn question leaves Questions and appears in Answered as one flat line, sorted by date: full title, ticket, Withdrawn pill, withdrawal date (1198, dark).
Visual change: docket-xg4.27/compact-658-light: the same flat line at 658, light.
Visual change: docket-xg4.27/expanded-1198-dark: expanded, it shows the ask, the options with Recommended beside its option, and the evidence (1198, dark).
Visual change: docket-xg4.27/expanded-658-light: the expanded row at 658, light.
Visual change: docket-xg4.27/filtered-1198-dark: the Withdrawn filter sits beside All and shows withdrawn questions alone (1198, dark).
Visual change: docket-xg4.27/filtered-658-light: the Withdrawn filter at 658, light.

```diff
 Questions
-  withdrawn question still listed, with its recommendation
 Answered
+  12-18  Approvals  Keep the late ferry?  Yes  test-1.1  >
+  When should off-season departures leave the board?  test-1.3  [Withdrawn]  Withdrawn Dec 17  >
 filters
-  All · No merges · Multiple choice · …
+  All · Withdrawn | No merges · Multiple choice · …
```

## Evidence

Made-up data, native window in headless Sway.

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc 0c05199aaa38bad0189477cd7435232868a03738

| Change | Before | After |
| --- | --- | --- |
| docket-xg4.27/compact-1198-dark | ![before](https://github.com/rpmessner/docket/blob/fa54d8fbb02fd584245ec9039f8f6562359d0f66/docket-xg4.27/compact-1198-dark/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/fa54d8fbb02fd584245ec9039f8f6562359d0f66/docket-xg4.27/compact-1198-dark/after.png?raw=true) |
| docket-xg4.27/compact-658-light | ![before](https://github.com/rpmessner/docket/blob/fa54d8fbb02fd584245ec9039f8f6562359d0f66/docket-xg4.27/compact-658-light/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/fa54d8fbb02fd584245ec9039f8f6562359d0f66/docket-xg4.27/compact-658-light/after.png?raw=true) |
| docket-xg4.27/expanded-1198-dark | ![before](https://github.com/rpmessner/docket/blob/fa54d8fbb02fd584245ec9039f8f6562359d0f66/docket-xg4.27/expanded-1198-dark/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/fa54d8fbb02fd584245ec9039f8f6562359d0f66/docket-xg4.27/expanded-1198-dark/after.png?raw=true) |
| docket-xg4.27/expanded-658-light | ![before](https://github.com/rpmessner/docket/blob/fa54d8fbb02fd584245ec9039f8f6562359d0f66/docket-xg4.27/expanded-658-light/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/fa54d8fbb02fd584245ec9039f8f6562359d0f66/docket-xg4.27/expanded-658-light/after.png?raw=true) |
| docket-xg4.27/filtered-1198-dark | ![before](https://github.com/rpmessner/docket/blob/fa54d8fbb02fd584245ec9039f8f6562359d0f66/docket-xg4.27/filtered-1198-dark/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/fa54d8fbb02fd584245ec9039f8f6562359d0f66/docket-xg4.27/filtered-1198-dark/after.png?raw=true) |
| docket-xg4.27/filtered-658-light | ![before](https://github.com/rpmessner/docket/blob/fa54d8fbb02fd584245ec9039f8f6562359d0f66/docket-xg4.27/filtered-658-light/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/fa54d8fbb02fd584245ec9039f8f6562359d0f66/docket-xg4.27/filtered-658-light/after.png?raw=true) |

- **Before:** `withdrawn` reproduced the withdrawn recommendation still in Questions and All showing five rows. A second round fixed the row layout: the title had started 158 px into the list instead of at its edge, unlike the picked pictures.
  **After:** all 12 Answered tests pass, covering both widths and themes, long-title wrapping, expand and collapse, evidence links and the 500-row history test.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 0c05199a on base 9d4c274f.

## Merge Danger

**Door:** two-way

**Blast Radius:** Questions and Answered

Withdrawn records aren't changed, only where they show. d9w (building) folds Answered into Needs you's Done filter and carries these rows over.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

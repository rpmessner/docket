## Summary

Tickets: docket-xg4.28
Design: docket-xg4.28 docket-q-c169d72725780c00 d84c264faedf62b28dd7d8f3d4e0e2ac634e0e894369f015895a20307e10f71c Ruled list
Visual change: docket-xg4.28/urgency-order: Board sections come in urgency order: Active, Cross-blocked, Idle, Outside epics, Finished (1198, dark).
Visual change: docket-xg4.28/compact-658: Finished is a compact ruled list of the three most recent epics with right-aligned "N of N done" and Show all (658, dark).
Visual change: docket-xg4.28/compact-1198: the same compact Finished list at 1198, light.
Visual change: docket-xg4.28/expanded-658: after Show all, every finished epic is listed (658, dark).
Visual change: docket-xg4.28/expanded-1198: the expanded list at 1198, light.

```diff
 Board (one project)
-  Active · Finished · Cross-blocked · Idle · Outside epics   (Finished as full cards)
+  Active · Cross-blocked · Idle · Outside epics · Finished
+  Finished · N
+  ─ epic title ─────────────── 12 of 12 done   (three most recent)
+  [Show all N]
```

## Evidence

Made-up data, native window in headless Sway; the expanded afters used a real pointer click.

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc 3dddfd23d20cf98cb1d2c8467957ae30e60df571

| Change | Before | After |
| --- | --- | --- |
| docket-xg4.28/urgency-order | ![before](https://github.com/rpmessner/docket/blob/87a9d01618d7fabc975cf1da7c9341dee9ad27c5/docket-xg4.28/urgency-order/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/87a9d01618d7fabc975cf1da7c9341dee9ad27c5/docket-xg4.28/urgency-order/after.png?raw=true) |
| docket-xg4.28/compact-658 | ![before](https://github.com/rpmessner/docket/blob/87a9d01618d7fabc975cf1da7c9341dee9ad27c5/docket-xg4.28/compact-658/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/87a9d01618d7fabc975cf1da7c9341dee9ad27c5/docket-xg4.28/compact-658/after.png?raw=true) |
| docket-xg4.28/compact-1198 | ![before](https://github.com/rpmessner/docket/blob/87a9d01618d7fabc975cf1da7c9341dee9ad27c5/docket-xg4.28/compact-1198/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/87a9d01618d7fabc975cf1da7c9341dee9ad27c5/docket-xg4.28/compact-1198/after.png?raw=true) |
| docket-xg4.28/expanded-658 | ![before](https://github.com/rpmessner/docket/blob/87a9d01618d7fabc975cf1da7c9341dee9ad27c5/docket-xg4.28/expanded-658/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/87a9d01618d7fabc975cf1da7c9341dee9ad27c5/docket-xg4.28/expanded-658/after.png?raw=true) |
| docket-xg4.28/expanded-1198 | ![before](https://github.com/rpmessner/docket/blob/87a9d01618d7fabc975cf1da7c9341dee9ad27c5/docket-xg4.28/expanded-1198/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/87a9d01618d7fabc975cf1da7c9341dee9ad27c5/docket-xg4.28/expanded-1198/after.png?raw=true) |

- **Before:** `finished_sections` failed all seven new tests on the tip: the old section order and no Finished header or disclosure. In the compact before, two Building cards sit below Finished.
  **After:** 26 Board tests pass; Show all works by pointer and by Enter or Space, and the expanded state is kept per project.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 3dddfd23 on base 9d4c274f.

## Merge Danger

**Door:** two-way

**Blast Radius:** Board

Graph, All projects, remote Boards and the Board inside an epic are unchanged; Close epic and copy actions stay.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

## Summary

Tickets: docket-xg4.36
Design: docket-xg4.36 docket-q-abe3089f8bc79218 f0ad6830e9559bc0a72e4cfac708d958512b929a4d992df9857ecb22fd470ed6 Ticket ID font
Visual change: docket-xg4.36/board-658-light: outside-epic ticket IDs use the 12 px monospace ticket ID font, like epic IDs (658, light).
Visual change: docket-xg4.36/board-658-dark: the same at 658, dark.
Visual change: docket-xg4.36/board-1198-light: the same at 1198, light.
Visual change: docket-xg4.36/board-1198-dark: the same at 1198, dark.

On the Board, tickets outside any epic showed their IDs in the sans body font. They now use the ticket ID font, keeping their accent colour, 14 px line height and row height.

```diff
 Board, Outside epics row
-  atlas-17   (sans)
+  atlas-17   (Theme::ticket_id_cached: 12 px monospace)
```

## Evidence

Made-up data, native window.

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc d1126b12d0b1525c381b09076849eaeea8ad9db9

| Change | Before | After |
| --- | --- | --- |
| docket-xg4.36/board-658-light | ![before](https://github.com/rpmessner/docket/blob/0e0b5be80c9ec2d8d41910478f2df68c7a905667/docket-xg4.36/board-658-light/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/0e0b5be80c9ec2d8d41910478f2df68c7a905667/docket-xg4.36/board-658-light/after.png?raw=true) |
| docket-xg4.36/board-658-dark | ![before](https://github.com/rpmessner/docket/blob/0e0b5be80c9ec2d8d41910478f2df68c7a905667/docket-xg4.36/board-658-dark/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/0e0b5be80c9ec2d8d41910478f2df68c7a905667/docket-xg4.36/board-658-dark/after.png?raw=true) |
| docket-xg4.36/board-1198-light | ![before](https://github.com/rpmessner/docket/blob/0e0b5be80c9ec2d8d41910478f2df68c7a905667/docket-xg4.36/board-1198-light/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/0e0b5be80c9ec2d8d41910478f2df68c7a905667/docket-xg4.36/board-1198-light/after.png?raw=true) |
| docket-xg4.36/board-1198-dark | ![before](https://github.com/rpmessner/docket/blob/0e0b5be80c9ec2d8d41910478f2df68c7a905667/docket-xg4.36/board-1198-dark/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/0e0b5be80c9ec2d8d41910478f2df68c7a905667/docket-xg4.36/board-1198-dark/after.png?raw=true) |

- **Before:** `standalone_ticket_ids_use_the_monospace_ticket_style` failed at 658: the ID rendered in the sans font.
  **After:** all three standalone Board tests pass, checking font family, 12 px size, 14 px line height, accent and 40 px row height at 658 and 1198.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at d1126b12 on base 9d4c274f.

## Merge Danger

**Door:** two-way

**Blast Radius:** Board

Font only; row actions, marks, lanes and other views are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

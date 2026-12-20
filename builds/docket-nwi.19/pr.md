## Summary

Tickets: docket-nwi.19
Design: docket-nwi.19 docket-q-155c859e972e2cb1 4cdce946de55309c6dc9cb8be33c6ac737d69845b244f966e42ff43991d5f062 Arrow pair
Visual change: docket-nwi.19/numbered: build projects show their place number left of the name, with up and down arrows beside Park and Pin.
Visual change: docket-nwi.19/first-last: the first row's up arrow and the last row's down arrow are disabled.
Visual change: docket-nwi.19/unlisted: a project with no saved place sits after the numbered ones, with no number.
Visual change: docket-nwi.19/error: a failed save keeps the old order and shows the reason under the row.

The Projects menu sets the order the Go queue ranks projects in. The arrows save straight to the existing `[builds].order` setting.

```diff
 Projects menu row (build project)
+  place number           1, 2, 3 ... left of the name
+  ↑ ↓                    beside Park and Pin; disabled at the ends
 on arrow
+  save [builds].order    (docket-nwi.10's setting; no new store)
+  failed save            old order kept, reason under the row
 watch-only and parked rows   unchanged: no number, no arrows
```

## Try it

Open the Projects menu in the window and press ↓ on your first project. It moves to second, and `docket capacity` ranks it second on the next read.

## Evidence

Made-up data, dark, 1198×760.

Captured: 3dc6286fabc6f51c23a8a45165990188bb841be5 43d8899f2137d4de7c8138e6340bf4a690035867

| Change | Before | After |
| --- | --- | --- |
| docket-nwi.19/numbered | ![before](https://github.com/rpmessner/docket/blob/12e8c8dfbbed55aaf5578adcffbcf9e35925e460/docket-nwi.19/numbered/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/12e8c8dfbbed55aaf5578adcffbcf9e35925e460/docket-nwi.19/numbered/after.png?raw=true) |
| docket-nwi.19/first-last | ![before](https://github.com/rpmessner/docket/blob/12e8c8dfbbed55aaf5578adcffbcf9e35925e460/docket-nwi.19/first-last/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/12e8c8dfbbed55aaf5578adcffbcf9e35925e460/docket-nwi.19/first-last/after.png?raw=true) |
| docket-nwi.19/unlisted | ![before](https://github.com/rpmessner/docket/blob/12e8c8dfbbed55aaf5578adcffbcf9e35925e460/docket-nwi.19/unlisted/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/12e8c8dfbbed55aaf5578adcffbcf9e35925e460/docket-nwi.19/unlisted/after.png?raw=true) |
| docket-nwi.19/error | ![before](https://github.com/rpmessner/docket/blob/12e8c8dfbbed55aaf5578adcffbcf9e35925e460/docket-nwi.19/error/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/12e8c8dfbbed55aaf5578adcffbcf9e35925e460/docket-nwi.19/error/after.png?raw=true) |

- **After:** 30 project tests pass, including nine order tests that click the rendered arrows, reread the saved settings and run the Go queue's rank: Birch becomes first on the next read.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at ad32a84b on base fd7d5635; 43d8899f is a clean merge of 3dc6286f with the project tests passing.

## Merge Danger

**Door:** two-way

**Blast Radius:** Projects menu

Writes only the existing order setting. A failed write changes nothing and says why.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

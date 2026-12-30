## Summary

Home for All projects now folds its read warnings into one line, so tickets come first when Herdr or the forge is down.

```diff
 <Home scope=all>
-  <Notice> × N          # one row per reason, each with Try again
+  <ReadsUnavailable count=N>
+    Details ⌄           # opens the original reasons in place, each with Try again
+    Try again           # stays visible; retries every reader for Home's scope
   <Lanes>               # unchanged
```

Also fixes a retry bug found in testing: after docket-boo.9 moved Home onto the window snapshot, Home's Try again refreshed only Landed, so the pull-request warning stayed after the forge came back. Try again now also refreshes the existing pull listings for Home's scope.

Tickets: docket-boo.16
Design: docket-boo.16 docket-q-f40406977fcd25df 8a4ebaa973cfc4665bfca6b9b209ec4498f4a9567edae49b3f91b08b5231f020 A: inline disclosure
Visual change: docket-boo.16/wide: warnings fold into one line at full width
Visual change: docket-boo.16/split: the folded line beside the review desk
Visual change: docket-boo.16/details: Details opens the reasons in place, each with Try again
Visual change: docket-boo.16/recovered: after Try again with the services back, the warning clears and the lanes fill

## Try it

Open All projects Home while Herdr or the forge is unavailable. Tab to **Details**, press Enter or Space: the reasons open in place with a Try again on each. Bring the services back and click **Try again**: the warning clears and On deck fills.

## Evidence

Made-up projects in a private Sway session, normal release builds on both sides, same sizes, theme and reader stubs.

Captured: 151a852079e9b14d3c930f4d3f262709f9dbeaf2 7f9e79343ace62f02ec6a738d131803bf9391983

| Change | Before | After |
| --- | --- | --- |
| docket-boo.16/wide | ![before](https://github.com/rpmessner/docket/blob/417e0ec991c383f642e281bbb09e5526636e7c02/docket-boo.16/wide/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/417e0ec991c383f642e281bbb09e5526636e7c02/docket-boo.16/wide/build-after.png?raw=true) |
| docket-boo.16/split | ![before](https://github.com/rpmessner/docket/blob/417e0ec991c383f642e281bbb09e5526636e7c02/docket-boo.16/split/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/417e0ec991c383f642e281bbb09e5526636e7c02/docket-boo.16/split/build-after.png?raw=true) |
| docket-boo.16/details | ![before](https://github.com/rpmessner/docket/blob/417e0ec991c383f642e281bbb09e5526636e7c02/docket-boo.16/details/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/417e0ec991c383f642e281bbb09e5526636e7c02/docket-boo.16/details/build-after.png?raw=true) |
| docket-boo.16/recovered | ![before](https://github.com/rpmessner/docket/blob/417e0ec991c383f642e281bbb09e5526636e7c02/docket-boo.16/recovered/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/417e0ec991c383f642e281bbb09e5526636e7c02/docket-boo.16/recovered/build-after.png?raw=true) |

The recovered "before" was opened with both services already up, because main's Try again doesn't refresh pull listings; the "after" was retried in place.

Other states, after: visible keyboard focus ![focus](https://github.com/rpmessner/docket/blob/417e0ec991c383f642e281bbb09e5526636e7c02/docket-boo.16/extras/build-keyboard-focus.png?raw=true) · a long reason wraps with Try again still visible ![long reasons](https://github.com/rpmessner/docket/blob/417e0ec991c383f642e281bbb09e5526636e7c02/docket-boo.16/extras/build-long-reasons.png?raw=true) · 16 projects in a bounded list, last one reachable ![bounded](https://github.com/rpmessner/docket/blob/417e0ec991c383f642e281bbb09e5526636e7c02/docket-boo.16/extras/build-bounded.png?raw=true) · a failed retry keeps the notices ![failed retry](https://github.com/rpmessner/docket/blob/417e0ec991c383f642e281bbb09e5526636e7c02/docket-boo.16/extras/build-failed-retry.png?raw=true) · Herdr back alone leaves the forge reasons ![partial recovery](https://github.com/rpmessner/docket/blob/417e0ec991c383f642e281bbb09e5526636e7c02/docket-boo.16/extras/build-partial-recovery.png?raw=true) · Blocked rows with no Finishing up cards ![blocked only](https://github.com/rpmessner/docket/blob/417e0ec991c383f642e281bbb09e5526636e7c02/docket-boo.16/extras/build-no-finishing-blocked.png?raw=true).

**Known gap, accepted by the owner (docket-q-1af519bf3cbc9691):** in a narrow window with many approvals and no Finishing up cards, the first ticket row is below the fold, and On deck says "Working out the order…" while Herdr is down. One scroll shows the rows. Follow-up design: docket-boo.17. ![busy split](https://github.com/rpmessner/docket/blob/417e0ec991c383f642e281bbb09e5526636e7c02/docket-boo.16/extras/build-no-finishing-crowded.png?raw=true) · diagnostic Home ![diagnostic home](https://github.com/rpmessner/docket/blob/417e0ec991c383f642e281bbb09e5526636e7c02/docket-boo.16/extras/build-diagnostic-warm-home.png?raw=true) and after one scroll ![scrolled](https://github.com/rpmessner/docket/blob/417e0ec991c383f642e281bbb09e5526636e7c02/docket-boo.16/extras/build-diagnostic-warm-home-scrolled.png?raw=true) · diagnostic Board ![board](https://github.com/rpmessner/docket/blob/417e0ec991c383f642e281bbb09e5526636e7c02/docket-boo.16/extras/build-diagnostic-warm-board.png?raw=true).

Outage speed (medians in ms, 8 projects, 1276 × 692, both services down, Board release 0ddc08a4). The second run was on a heavily loaded machine (load 18–39 on 16 cores), so it is a sample, not a clean comparison:

| Run | Build | Cold control | Warm control | Cold first rows | Warm first rows |
| --- | --- | ---: | ---: | ---: | ---: |
| before docket-boo.9 | Board | 2,519 | 42 | 1,967 | 93 |
| before docket-boo.9 | Home | 2,209 | 36 | none (0/3) | none (0/6) |
| after docket-boo.9 | Board | 5,075 | 143 | 3,413 | 149 |
| after docket-boo.9 | Home | 4,438 | 151 | none (0/3) | none (0/6) |

Home draws no ticket row in the first screen in this fixture during an outage; that is the accepted gap above, which docket-boo.17 fixes.

- `scripts/gate.sh` on Rust 1.101.0 stops at Clippy with the same eight findings as clean main 151a8520 (fixed separately by docket-cc1). The remaining steps passed separately: no-desktop build, 2,801 Rust tests, `cargo deny`, lint floor, text guard, 116 script tests, 36 Mac checks (one skipped), `docket check`.

## Merge Danger

**Door:** two-way. Presentation of existing warnings plus a wider retry; no records change.

**Blast Radius:** small. Home's warning area and its Try again.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

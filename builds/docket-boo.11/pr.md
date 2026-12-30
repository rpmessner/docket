## Summary

A Finishing up card whose tests are running now says so, with a static blue dot and the time since they started. If no result arrives within 45 minutes, the card moves to Stuck.

```diff
 Finishing up card status (ticket_state)
-  In review                         # tests running looked like waiting
+  ● Tests running · 12 min          # gate started for this head, no result yet
+  Stuck: No test result after 45 min
   In review                         # result recorded, or no start line (two-hour idle rule unchanged)
```

A pass or fail clears a start only for the same head. Old records with no start line read as before. `docket ticket-state` reads the same records as Home.

Tickets: docket-boo.11
Design: docket-boo.11 docket-q-7455fec125a7f86c 69644de566d0041d720a3dc650d10f28c97b9f7ee8a7d63478933d07159c594e B: status line with a dot
Visual change: docket-boo.11/wide: a Finishing up card says "● Tests running · 12 min"; one 45 minutes old shows in Stuck as "No test result after 45 min"
Visual change: docket-boo.11/narrow: the same card with the Review desk open

## Try it

Open Home while a review gate runs for a ticket. Its Finishing up card shows "● Tests running" with the minutes since it started, and `docket ticket-state --json` reports the same state. Once the result is recorded, the card goes back to "In review".

## Evidence

Made-up Harbor repo, release builds on both sides, private Sway, isolated Herdr and forge stubs, same fixture. The after pictures match option B pixel for pixel.

Captured: f47bef5c639a68a0f0937db8d33ea4060132748e d13956e45931fbd03508fac0f56aeb78f80cf5c0

| Change | Before | After |
| --- | --- | --- |
| docket-boo.11/wide | ![before](https://github.com/rpmessner/docket/blob/635afbbfd78236e6a022fb73d810773e6e539b21/docket-boo.11/wide/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/635afbbfd78236e6a022fb73d810773e6e539b21/docket-boo.11/wide/build-after.png?raw=true) |
| docket-boo.11/narrow | ![before](https://github.com/rpmessner/docket/blob/635afbbfd78236e6a022fb73d810773e6e539b21/docket-boo.11/narrow/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/635afbbfd78236e6a022fb73d810773e6e539b21/docket-boo.11/narrow/build-after.png?raw=true) |

- Clock tests cover both 45-minute boundaries. The command-line replay covers old records, plus results that match and don't match the head.
- Full workspace run on 81dfdc6e, with private `TMPDIR` and `XDG_DATA_HOME`: 2,812 passed, 1 failed. The failure is `owner_unfixable_picture_offers_send_back`, which fails the same way on clean main c72a6777 when the data folder is empty.
- After the docs-only merge of main, all 14 Home tests pass on d13956e4.
- Formatting and `docket check` pass. Clippy shows only main's eight known Rust 1.101 findings, which docket-cc1 fixes.

## Merge Danger

**Door:** two-way. It reads existing gate records and adds one status line.

**Blast Radius:** small. Only the Finishing up and Stuck lanes on Home, and `docket ticket-state`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

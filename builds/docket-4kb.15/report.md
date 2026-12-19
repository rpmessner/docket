# docket-4kb.15 · Footer mockups only

**Direct** keeps Focus or Start coordinator one click away. It separates the running count from the limit menu and puts stalled work beside the offline notice. **Status-bar** puts coordinator actions in the status menu and pairs the build menu with an eight-slot meter. It groups stalls with capacity. Both use a single 44 px panel with 32 px Rail controls, 12 px taller than today. I prefer direct for frequent focus switching; status-bar makes remaining capacity easier to scan.

Both options apply to all six changes below. Well shows t42 and three of eight builds. Attention shows Herdr offline, three stalled, unknown running count, the waiting reason and Set build limit. None shows no coordinator with the same capacity as well. Before is the unchanged well footer. Local source: `~/dev/utils/docket-footerround/.pi/design/docket-4kb.15/footer-{658,1198}/`. Coordinator split by state for publication. All 14 unique local PNGs match the following pinned blobs byte for byte.

## footer-658-well · today / status-bar / direct
Image: https://github.com/rpmessner/docket/blob/0b3f6fbcac51c41df88feb9da034754a5d5897bc/docket-4kb.15/footer-658-well/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0b3f6fbcac51c41df88feb9da034754a5d5897bc/docket-4kb.15/footer-658-well/status-bar.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0b3f6fbcac51c41df88feb9da034754a5d5897bc/docket-4kb.15/footer-658-well/direct.png?raw=true

## footer-658-attention · status-bar / direct
Image: https://github.com/rpmessner/docket/blob/0b3f6fbcac51c41df88feb9da034754a5d5897bc/docket-4kb.15/footer-658-attention/status-bar.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0b3f6fbcac51c41df88feb9da034754a5d5897bc/docket-4kb.15/footer-658-attention/direct.png?raw=true

## footer-658-none · status-bar / direct
Image: https://github.com/rpmessner/docket/blob/0b3f6fbcac51c41df88feb9da034754a5d5897bc/docket-4kb.15/footer-658-none/status-bar.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0b3f6fbcac51c41df88feb9da034754a5d5897bc/docket-4kb.15/footer-658-none/direct.png?raw=true

## footer-1198-well · today / status-bar / direct
Image: https://github.com/rpmessner/docket/blob/0b3f6fbcac51c41df88feb9da034754a5d5897bc/docket-4kb.15/footer-1198-well/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0b3f6fbcac51c41df88feb9da034754a5d5897bc/docket-4kb.15/footer-1198-well/status-bar.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0b3f6fbcac51c41df88feb9da034754a5d5897bc/docket-4kb.15/footer-1198-well/direct.png?raw=true

## footer-1198-attention · status-bar / direct
Image: https://github.com/rpmessner/docket/blob/0b3f6fbcac51c41df88feb9da034754a5d5897bc/docket-4kb.15/footer-1198-attention/status-bar.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0b3f6fbcac51c41df88feb9da034754a5d5897bc/docket-4kb.15/footer-1198-attention/direct.png?raw=true

## footer-1198-none · status-bar / direct
Image: https://github.com/rpmessner/docket/blob/0b3f6fbcac51c41df88feb9da034754a5d5897bc/docket-4kb.15/footer-1198-none/status-bar.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0b3f6fbcac51c41df88feb9da034754a5d5897bc/docket-4kb.15/footer-1198-none/direct.png?raw=true

## Verification and critique

Real GPUI offscreen windows at 658×580 and 1198×684 using the Rail fixture (six epics, 30 tasks, docket-dnc.37.17, long titles). Inspected every final image at full size. No overlapping groups, clipped glyphs or obstructing overlays. GPUI bounds checks: 644/1184 px inner widths, 10 px side insets and at least 5 px vertical clearance for both designs. Left-to-right clearances in px, well / attention / none: status-bar 269 / 47 / 278 narrow and 809 / 587 / 818 wide; direct 225 / 43 / 172 and 765 / 583 / 712. Today 416 / 956.

- Hierarchy/composition: fixed prominent divider focus by capturing the live offscreen frame with desk focus. All seven wide renders have a solid dark well (#101019) at x775–782, y62–621. Narrow has no split. Proximity: 6–10 px within groups, at least 43 px between groups.
- Affordance: moved the misplaced coordinator chevron to the trailing edge. Density/typography: replaced unnecessary truncation with “Running: unknown · Approved work waits for Herdr” and kept the full original tooltip. It fits at both widths.
- Colour: no remaining issue in the pictured footer. Stalled text on wash 4.86:1; amber action on surface 11.57:1. Text carries meaning without colour. Brand lens skipped: no brand reference files.

## Standards

Reviewed 604496354c97b0652ff5667eef25360787e9fac1...528409a73d884e06af74a6dd5a597b50f8b27b7f. Throwaway test fixture only (`input_tests/kit.rs`, `input_tests/kit/footer.rs`, test-only hook in `view.rs`). Fixed initial Clippy findings on interior mutability, file writes, allocation, length and formatting. No open findings.

## Spec

Six comparisons and two baselines verified. No remaining mockup issues. Static examples, not working controls. After the owner picks, the product build must preserve existing actions including Resume and Send again, global/repo steppers, keyboard names and tooltips, limit reached and All projects. No product changes to merge or try.

## Risk and checks

No persistence, wire, public API, shared config or concurrency changes. The mockup uses a per-app fixture and isolated recording Herdr client. No live windows or scratch terminals started. `footer_round` with FOOTER_ROUND set: 1 passed. Gate had already run before waiver: final `scripts/gate.sh` exit 0, window 504 passed / 0 failed, advisories/bans/licenses/sources OK, lint floor OK (68 entries, 6 crates), text guard OK (881 tests, 0 expectations), Python 10 OK. Main checkout `docket check`: valid, no errors, unrelated claimed-but-not-running warnings. Do not publish the prototype branch.

## Summary

Tickets: docket-nwi.51
Design: None: nothing a user sees changes.

Gates finish about 2m20s sooner, and each gate now logs where its time went.

```diff
 Cargo.toml
+[profile.test.package]   # tests only; assertions and overflow checks stay on
+gpui = 1; cosmic-text, harfrust, skrifa, ttf-parser, image, png = 2
 scripts/gate.sh  (protected; owner approved docket-q-0ae3acf691421847)
-  step: run it; print its time only when it passes
+  step: run it; print its time either way; return its exit status unchanged
 scripts/gate_slot.py  (protected; same approval)
+  print "gate: total Ns (including slot wait)" when the gate ends
```

The window tests spend most of their time in real layout, font shaping, rasterizing and PNG encoding, which run unoptimized in a test build. Optimizing those seven libraries for tests cut the window test binary by 28%. Optimizing `docket-window` itself added a 50-second rebuild and gained nothing, so it stays as it was. The gate's checks are unchanged: same eight steps, in the same order, with the same filters.

## Evidence

Warm runs at the same base, on a loaded desktop, all values in seconds:

| Step | Before | After |
| --- | ---: | ---: |
| workspace tests | 636 | 502 |
| window test binary | 358 | 257 |
| gate after admission | 653 | 512 |

- **Same tests:** the four successful runs ran the same 2,087 Rust tests across 85 suites, with none ignored.
- **A failure still stops the gate.** A deliberately wrong assertion failed the gate with exit 101: it logged `test 2s` and `total 78s (including slot wait)`, and didn't go on to `deny`.
- **Target missed:** the builder set a 30% target after measuring. The result is 22% for the whole gate and 21% for the test step.
- **Not measured:** a cold-cache run after the change, and native macOS test runs.
- **Gate:** `scripts/gate.sh` passes at 394651c7.

## Merge Danger

**Door:** two-way

**Blast Radius:** test-builds

Only test builds compile differently. Release and dev builds are unchanged. The test profile keeps `debug_assertions` and `overflow_checks` on for every optimized unit, on both Linux and aarch64 macOS. docket-nwi.38 rewrites `gate_slot.py`'s queueing; keep this change's three lines in `main()` when merging.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

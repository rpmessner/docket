## Summary

Tickets: docket-a5b
Design: None: nothing a user sees changes.

Two window tests stop failing when the machine is busy, and still fail when what they check breaks. Test code only.

```diff
 pulls::images::tests::sixteen_pictures
-  all 16 pictures load within a wall-clock bound
+  the first batch starts more than one download before any result returns
   all 16 load; an aged disk cache causes no extra fetches (unchanged)
 input_tests::list_header::list_header_shows_quiet_legend_and_inline_search_hints
-  the last input record is a Click with hit None
+  the legend click adds exactly one Click with hit None (frame records ignored)
   layout and search hint checks (unchanged)
```

## Evidence

- **Before:** pausing the picture test 4.2 s after its first fetch reproduced `serial loading: 5.967650227s`; under parallel load the List test failed because 205 ms and 332 ms frame records followed the click.
- **After:** both pass 20 runs in a row while the 969-test window suite runs alongside on two CPUs with extra CPU load.
- **Still catches breakage:** a serial loader (six parallel downloads set to one) fails with `serial loading: 1 download in flight`; removing the List search hint fails with `missing List search hint`.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 24c0ee53 on base 40833877.

## Merge Danger

**Door:** two-way

**Blast Radius:** tests

Two tests' assertions change; no product code.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

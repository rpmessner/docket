## Summary

Tickets: docket-663
Design: None: nothing a user sees changes.

Makes docket's full test suite pass on macOS (`scripts/mac/check.sh --full`), without loosening any check on Linux. One product fix; everything else was a test fixture that assumed Linux.

```text
product
  close: recognise the main checkout through a path alias (macOS /var -> /private/var),
         so a closed ticket's Go mark is removed and its score kept
fixtures (assumed Linux)
  paths      physical cwd vs given path; runtime root owned 0700; separate runtime and config dirs
  tools      BSD script(1) arguments; /bin/rm, not a /usr/bin-only PATH; keep hc's install preflight
  rendering  pin the palette before sampling (macOS light system palette);
             read bounds and pixels from the same frame (native font differs from Geist);
             fixture widths with room for wider fallback glyphs
```

No pixel value, approval check or overflow count was relaxed: each test still checks what it checked, in the frame it renders.

## Evidence

- **Mac (work_mac, scratch clone, made-up data):** run `mac-663-f2bdf4d8` at this head passed all 8 steps, 1850 tests, 0 failures. The three earlier runs found 6, 6, 4 and 4 failures, each fixed in turn.
- **Linux:** every Mac failure was reproduced first with a stand-in (symlinked `TMPDIR`, BSD `script`, Darwin directory checks, light system palette, wider fallback glyphs), then passed with the fix. No stand-in is in the branch.
- **Product fix, before:** under a symlinked `TMPDIR`, closing reported "Run check --clean-closed in the main checkout." and left the Go mark. **After:** the mark goes and the score survives; linked, open and missing-ticket cases still keep the mark.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at f2bdf4d8 on base 40833877.

## Merge Danger

**Door:** two-way

**Blast Radius:** tests

Tests only, apart from how close resolves the checkout path.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

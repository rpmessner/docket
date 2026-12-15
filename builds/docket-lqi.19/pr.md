## Summary

The window's offscreen tests can now run on a Mac. On the hosted Mac job this takes the window suite from 327 failing tests to 30. Nothing the window draws changes, on Linux or macOS.

```text
before   offscreen tests asked GPUI for a Mac platform off the main thread -> "Mac platform not created on main thread"
after    crates/docket-platform builds the Apple text system directly for headless use;
         a missing renderer fails with "offscreen renderer unavailable: <cause>" instead of a bare error, no live fallback
         capture files are written exclusively, mode 0600, and never overwrite

Cargo (macOS only, allowed for this slice by the coordinator; cargo deny passes with deny.toml unchanged)
  gpui_platform_apple 0.3 with font-kit, optional, enabled by the window feature; one edge added to Cargo.lock
```

## Evidence

Nothing to try by hand: the result is the hosted Mac job.

| Suite on macos-15 | Other branches today | This branch (run 49447199454) |
| --- | --- | --- |
| Core | 95 pass | 95 pass |
| Window, offscreen | 87 pass, 327 fail | **302 pass, 30 fail** |
| Platform | 14 pass | 12 pass, 1 flaky test fails (below) |
| CLI without the window | 22 pass, 7 fail | 22 pass, 7 fail (unchanged) |

- The 30 remaining window failures are not from this slice: document, evidence and drawer tests need protected reads (docket-lqi.7, next pull request), plus selection tests and five wake tests. They and the rest are listed in docket-lqi.22.
- The failing Platform test (`idle_cost`) measures CPU on a shared runner and fails on most branches with identical code; it came in with file watching, not here.
- Linux: with no display variables set the fixture renders two non-blank images at 1x and 2x; `scripts/gate.sh` exits 0 at this head, which contains the current integration tip.

**Not verified:**
- The Mac job is still red overall and still does not block. This slice removes most of the red, not all.
- Sharpness, clipping and native controls on a real Mac screen are a hand check on work_mac; fixtures do not establish them.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

macOS builds gain one already-pinned dependency; test helpers change where and how they write capture files.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

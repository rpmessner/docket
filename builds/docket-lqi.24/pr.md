## Summary

Tickets: docket-lqi.24

Design: None: nothing a user sees changes.

Tests only. 21 window tests failed on GitHub's macOS runner. Every one was a test assuming Linux, not the window behaving differently on a Mac; each was reproduced on Linux by changing that one condition before it was fixed.

| Tests | Assumed | Now |
| --- | --- | --- |
| divider (6), footer (2) | dark mode (the runner uses light) | read the window's resolved theme |
| menu ellipsis, two Timeline layouts | bright text on dark paper | compare ink against the rendered palette |
| dock (4) | the temporary folder's path has no link in it (on a Mac it does) | resolve it the way the product already does |
| rail (4) | the shell's `echo` leaves JSON escapes alone | `printf '%s'` |
| one notice test | `mv` on a restricted path | `/bin/mv`, and fail if the move fails |
| design card colours (flaky) | two separate renders match | read both colours from one frame |

No assertion was dropped and no test is skipped on the Mac. The last row removes the chance of a mismatch; the flake's cause is not proven.

## Evidence

- Linux: the 69 affected tests pass in forced light mode and normally; `scripts/gate.sh` exited 0 (592 window tests).
- Mac: GitHub's full macOS run on this branch passed with no failures (before: 21 failed in run 49947670288): https://github.com/rpmessner/docket/actions/runs/49953597793

Nothing to try: tests only.

## Merge Danger

**Door:** two-way

**Blast Radius:** tests

🤖 Generated with [Claude Code](https://claude.com/claude-code)

## Summary

Tickets: docket-e7x.3

Brings the rest of today's approved work onto `main`. Pull request 416 made `main` the work branch again, but it was cut before four pull requests merged into the old work branch, so `main` has been missing them since. Nothing here is new work: every change was approved and merged once already, at the heads named below.

```text
main (070066c4: #416, #495, #496)
  + feat/docket-dnc.37.3-split-desk @ 87e8c8a9
      #469  Dock badge for unhandled owner asks (macOS)      docket-p9m.21
      #492  Pull request Change list                          docket-xg4.38
      #493  Pause control in the footer                       docket-krs
      #494  Review desk                                       docket-1ph.8
  = c68e8cd1   (49 commits ahead of main, 102 files, +6242 -636, no file deleted)
```

The window does change for anyone running a build of `main`: it gains the Review desk, the Change list, the footer pause control and the Mac Dock badge. Each was shown and approved with pictures on its own pull request; this one adds no pictures of its own.

Merge resolutions, all in ticket records: `tickets/docket-1ph.8.md`, `tickets/docket-krs.md` and `tickets/docket-xg4.38.md` conflicted (the old branch had them open, `main` had them closed) and take the closed records from `main`; no body text or notes were dropped. Source merged without conflicts, including #495 and #496. `docket.toml` is `main`'s, byte for byte, with no `work_branch` line.

Protected paths in the diff, all from #469 as approved there: `scripts/mac/capture-dock-badge.py`, `scripts/mac/capture-dock-badge.swift` and their two tests.

## Try it

Nothing to try before merge beyond what the four pull requests showed. After merge the installed window is rebuilt from `main` and should look as it does now (it already runs 87e8c8a9) plus the footer changes from #495 and #496: "Coordinator: stopped" with Resume when a coordinator's terminal is a bare shell, scoped footer numbers, and "N stalled" as a button.

## Evidence

- **Before:** `git merge-base --is-ancestor 87e8c8a9 origin/main` fails: `main` lacks the four pull requests.
  **After:** at c68e8cd1 it succeeds for 87e8c8a9, 4b438090 (#416), 9b282791 (#495) and 070066c4 (#496).
- `git show --remerge-diff c68e8cd1` is empty; the only hand resolutions are the three ticket files in 9d4e3cab.
- Gate: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, exit 0 at c68e8cd1 on base 070066c4. The first run failed only on the known pull-observation lock flake (docket-p9m.19.8) and passed on the rerun.

Not verified: macOS at this head. The last Mac check, at 87e8c8a9, passed 8 of 9 steps; the failing step is one docket-core questions test that fails only on macOS (docket-vra). The Mac check runs again after merge.

## Merge Danger

**Door:** two-way

A merge commit; reverting it returns `main` to 070066c4.

**Blast Radius:** everything

It is 49 commits and four features at once, so every open branch that was built on the old work branch can then target `main` cleanly: pull requests 479, 482 and 488 get retargeted, and five reviewed builds publish after it. Until it merges, installing from `main` would remove the Review desk and Change list from the window, which is why nothing has been installed since #494.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

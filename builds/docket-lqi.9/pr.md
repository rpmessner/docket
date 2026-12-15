## Summary

Tickets: docket-lqi.9

Notes are dated in the machine's local time on macOS exactly as on Linux. The behaviour was already right; this adds the test that proves it across a date boundary and records in the Mac spec how the timezone is found.

```text
docket note <ticket> "text"
  date = today in the system timezone
test (new): run the real command twice in a temporary project,
  once as Honolulu (UTC-10), once as Kiritimati (UTC+14)
  the two saved dates differ, and each equals what /bin/date says there
```

## Try it

Nothing to try in the window. On the Mac, in the docket checkout: `cargo test --locked -p docket-cli --no-default-features --test write tests::note_dates_match_local_date -- --exact` prints `1 passed; 0 failed`. No window opens and no real tickets change.

## Evidence

- **Before:** no test covered a note written on either side of a date boundary.
  **After:** the rollover test passes on Linux, with the existing note test: 22 passed, 0 failed.
- `scripts/gate.sh` exited 0 on the branch merged with the current integration branch.

No pictures: nothing a user sees changes.

**Not verified:** the test has not run on a Mac at this head. The hosted Mac check runs when this batch reaches `main` or when started by hand.

## Merge Danger

**Door:** two-way

**Blast Radius:** none

One test and two lines of the Mac spec. No product code changes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

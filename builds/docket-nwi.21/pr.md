## Summary

Tickets: docket-nwi.21
Design: None: nothing a user sees changes.

`docket capacity report` turns the slot wait history into numbers for each project and job kind: how long work waited for a slot, how long from Go to start, and how many minutes a slot sat free while work waited.

```text
docket capacity report [--json]       # works anywhere, reads only the wait history
Project      Job     Waits Wait med Wait p90   Starts Go→start med   p90
docket       new         2      2.5      4.0        2          6.5   8.0
Idle with work waiting: 7.0 min. Unmeasured (no total recorded yet): 4.0 min.
```

```diff
 wait history, granted line
+  total    the machine's slot total at grant time (additive; older lines have none)
```

- **Slot wait:** from a job entering the line to its grant.
- **Go to start:** from `go_at` to the started line.
- **Idle:** minutes with fewer slots held than the total while a job waited. The total comes from the latest granted line that records one.
- **Unmeasured:** minutes with work waiting before any total was recorded. They're reported apart and never counted as idle.

## Evidence

- **Hand-counted fixture:** the medians, p90s, 7 idle minutes and 4 unmeasured minutes match the counts written in the test.
- **Edge cases:** a granted line with no total counts as unmeasured, an odd number of samples, and an empty history.
- **CLI probe:**
  - the fixture history prints the table above, and `--json` gives the same numbers in seconds;
  - an empty data folder prints "No slot waits in the wait history yet.";
  - a torn last line is skipped.
- **Live history:** a read-only run reports 129.3 unmeasured minutes, because the existing grant lines predate `total`.
- **Gate:** the full gate is recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** slot history

- **History format:** granted lines gain an additive `total` field. Older docket binaries ignore it, and older lines load without it.
- **No lock:** the report reads without the machine lock. A line caught mid-write is skipped, which costs one sample, not a wrong number.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

## Summary

Tickets: docket-pp0

Design: None: nothing a user sees changes.

The fix from pull request 267 (opened against main), brought to the integration branch. With another machine connected, Herdr lists that machine's terminals here too (as `machine/tN`). Docket queried each one inside its 250 ms budget, so it could report Herdr as unavailable, and another machine's coordinator could count as coverage here.

```diff
 reading this machine's live terminals
-  every address hc ls lists
+  only addresses without a machine name (no "/")
   used by: the live snapshot, coordinator history,
+           and the stopped-build check (an idle terminal on another machine
+           no longer counts as a stopped build here)
 Focus on another machine's coordinator   unchanged
```

## Evidence

- 267's test failed on the base here (it found the other machine's terminal) and passes now. A second regression test: the stalled board no longer lists a report for an idle terminal on another machine.
- The fake Herdr recorded one local query and none for the other machine, live or finished.
- Focus on a far coordinator still works: all 11 machine tests pass.
- `scripts/gate.sh` exited 0: 975 Rust tests passed.

On this machine on 2026-12-17, Herdr listed 3 terminals from another machine out of 18.

**Not verified:** with real network delay to another machine, or in your window.

Nothing to try: you would notice only that Herdr stops being reported unavailable while the Mac is connected.

## Merge Danger

**Door:** two-way

**Blast Radius:** local

🤖 Generated with [Claude Code](https://claude.com/claude-code)

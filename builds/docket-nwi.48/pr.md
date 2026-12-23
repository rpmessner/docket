## Summary

Tickets: docket-nwi.48
Design: None: nothing a user sees changes.

The consumer-contract warning ("dispatch launcher declares no version …") prints once a day per consumer and problem, instead of on every docket command.

```text
any docket command
  current declaration              → no warning
  same problem stamped today       → no warning
  new problem or new local day     → save today's stamp and warn
  stamp unavailable                → warn without failing the command
```

The warning text, required version and declaration format don't change.

## Evidence

- **Before:**
  - an old marker suppressed the first warning;
  - the warning stayed silent the next day;
  - a directory where the stamp belongs suppressed it;
  - a new version problem reused the missing-version stamp.
- **After:**
  - All 28 contract tests pass.
  - Eight concurrent `ready --go` calls across two repos printed one warning per consumer, with valid JSON on stdout.
  - With the stamp folder read-only, the warnings still printed.
  - The gate passed at the head.

## Merge Danger

**Door:** two-way

**Blast Radius:** cli

The only new state is a warning date under docket's per-user data folder.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

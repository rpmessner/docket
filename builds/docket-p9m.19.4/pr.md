## Summary

Tickets: docket-p9m.19.4
Design: None: nothing a user sees changes.

Fifth slice of "Don't run builds that edit the same files side by side" (docket-p9m.19): a read-only report that scores one week of collision verdicts, per project, without changing any grant. The week started at 2026-12-20 21:27 UTC for docket and skills; dotfiles starts at its first scored grant.

```text
scripts/collision_report.py   (local records + cached Git objects; no fetch, no GitHub)
  per project, for a window:
    conflict send-backs and distinct PRs, landed PRs, send-backs per 100 landed,
    tip-merge share, scored grants and starts, unknowns,
    hypothetical waits (completed / censored),
    conflict audit against the start-time verdict,
    sampled trial merges in a temporary repository
  missing data prints as missing, never zero
  --scoring-rule / --merge-policy label the period; a mid-week change splits it
```

No setting was changed: scoring already records for every configured project since #467.

## Evidence

- **Before:** the first fixture returned `None` for two conflict heads on one pull request; later fixtures had no wait or audit output, and a damaged history line raised `KeyError: 'verdict'`.
- **After:** 7 report tests pass, covering the first-scored-grant anchor, the duration cap, period labels, skipping a damaged row, landed counts, tip-merge share, wait estimates and censoring, and legacy unscored history. A real conflicting trial merge runs in a temporary repository and leaves the source repository's objects unchanged.
- **Dry run** on live records (20:28–21:12 UTC): docket 7 scored grants and 8 starts, skills 1 and 1, dotfiles none yet.
- **Not measured:** idle slots while other approved work waited (docket-p9m.19.6), and trial merges for sampled pairs, which need each build linked to its later pull request (docket-p9m.19.7). The report marks both as missing.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at b2752147 on base 40833877.

## Merge Danger

**Door:** two-way

**Blast Radius:** report-only

A new script and its notes; nothing that runs during builds or merges reads it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

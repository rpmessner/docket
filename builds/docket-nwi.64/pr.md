## Summary

`docket capacity report` can now answer "how did last week go" by itself: a time window and per-project totals, with no hand-made projection.

```diff
 docket capacity report [--json]
+  --since <RFC 3339>   inclusive
+  --until <RFC 3339>   exclusive
+  --by-project         pool samples across job kinds, then median and nearest-rank p90
```

```text
a wait counts when its grant lands in the window; a Go → start sample when its start does
both keep their full duration, even if they began before --since
waits, occupied slots and the latest total carry in from before the window
first start: one per ticket, with Go and start both in the window
```

The default output (no flags) is unchanged. `--by-project` adds a `projects` array; each entry has `project`, plus `slot_wait`, `go_to_start` and `first_go_to_start`, each `null` or `{count, median_secs, p90_secs}`.

Tickets: docket-nwi.64

## Try it

```sh
docket capacity report --since 2026-12-20T16:01:42Z --until 2026-12-27T16:01:42Z --by-project
```

You should see one row per project. docket shows 414 waits with a p90 of 14,530 s, matching the live-week note from docket-nwi.22.

## Evidence

- **Before:** the window and project rollup needed a scratch projection script (docket-nwi.22).
- **After:** on the same snapshot (SHA-256 `136425aa…4133`), the new flags reproduce all 24 job-kind rows and all five project and first-start rows in the live-week note.
- New report tests failed first and pass now (8/8). A 20-event fixture with waits crossing both window edges matches the projection script in all three modes.
- The JSON with no flags is byte-identical to the previous binary on the real snapshot. The report writes neither the journal nor its checkpoint. Malformed, equal and reversed bounds exit 2.
- Full gate passed at a5c24927.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Read-only command; the new fields are opt-in and existing consumers see the same output.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

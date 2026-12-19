## Summary

Tickets: docket-odc
Design: None: nothing a user sees changes.

`docket stalled` now accounts Go wayfinder tickets as map work instead of "Nothing is working on this".

```diff
 account_at(ticket)
   direct evidence (build, question, step, hold)
   slot wait
+  map work: a Go ticket with a wayfinder:* label -> kind "map", map = nearest wayfinder:map ancestor
   blockers
-  otherwise -> stalled "Nothing is working on this"
+  otherwise -> stalled
```

- Dependants blocked by map work show `waiting for map work`.
- The window's Go ledger is unchanged by design. Its map row is follow-up docket-3gh, which has the design label.

## Evidence

- `wayfinder_go_accounts_as_map_naming_its_epic` (CLI) failed first (`left: "stalled" right: "map"`), then passed. It covers three cases:
  - under a map: kind `map`, with the map's ID;
  - with no map ancestor: kind `map`, with no ID;
  - an unlabelled Go ticket: still `stalled`.
- `map_work_keeps_the_idle_display_in_the_ledger` checks that the window shows nothing new.
- The full gate is recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** stall reports

The `stalled --json` change is additive: a new `kind` value, `map`, and an optional `map` field. Consumers that read only `stalled` stop seeing map tickets there, as intended.

A map ticket whose blocker is stalled no longer passes that stall on; the blocker still reports on its own row.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

## Summary

Tickets: docket-8i6.1

Design: None: nothing a user sees changes.

First slice of one coordinator per initiative (spec `docs/specs/epic-coordinators.md`, decisions 1, 2, 9, 12). A coordinator's Herdr labels can now carry `scope=<top-level epic id>`, and docket knows which coordinator covers which work. Nothing routes differently yet.

```text
coordinator lookup (live, conflict, ended history)
  match checkout AND scope
  no scope label        -> repo coordinator
  empty or null scope   -> never the repo coordinator
  two live for one scope -> conflict for that scope only

docket ready --go --json  [--scope EPIC | --scope repo]
docket stalled --json     [--scope EPIC | --scope repo]
  slots and blockers counted once, for the whole repo
  then rows filtered to the ticket's top-level epic (or the epic itself)
  repo = everything not under a live initiative coordinator
  no --scope -> byte-identical to before
```

For the next tickets: `Repository::initiative(id)` gives a ticket's top-level epic; `Config::initiatives` lists live scoped coordinators by scope; `Config::link_for(root, Some(epic))` gives one initiative's coordinator link, including recovery.

## Evidence

- Before: with a repo coordinator and a scoped one live, the fake-Herdr CLI test picked the scoped one as the repo coordinator, and `--scope` was refused as unknown.
- After: coordinator tests 3 passed, stalled tests 16 passed. They cover two live initiatives, nested epics, uncovered epics, per-scope conflict, and missing or malformed scope.
- Unscoped `ready --go` and `stalled` output was captured from the base and compared byte for byte (only generated Go times normalized).
- `scripts/gate.sh` exited 0.

Nothing to try: no command or screen changes without `--scope`, and nothing starts scoped coordinators yet.

## Merge Danger

**Door:** two-way

**Blast Radius:** coordinator lookup (every Focus, Start and notice goes through it)

🤖 Generated with [Claude Code](https://claude.com/claude-code)

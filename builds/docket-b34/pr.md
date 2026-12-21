## Summary

Tickets: docket-b34

Design: None: nothing a user sees changes.

A build stopped on the owner's instruction held its ticket with a re-scope hold, which the stall check reports after an hour (and flags its dependants). It now holds on the instruction itself.

```diff
 docket hold <id> --reason TEXT --waits-on
   <ticket> | <question> | <step> | <pull URL> | owner | rescope
+  | instruction:<12 lowercase hex>    held, no time limit, no step card; release on "resume"
```

## Evidence

- **Before:** three new tests failed at hold creation with `expected a valid wait target`.
- **After:** they pass. Two hours on, Go accounting reports the ticket Held and its dependant blocked by it, not stalled; Your steps shows 0; malformed IDs (empty, short, long, uppercase, non-hex) are refused.
- Round trip in a scratch store with the built CLI:

```text
$ docket hold app-vbe --reason Stopped --waits-on instruction:f960114c3a07 --json
{"reason":"Stopped","waits_on":"instruction:f960114c3a07",...}
$ docket check --json        -> valid, no errors
$ docket step list --json    -> []
$ docket release app-vbe     -> hold list empty
```

- `scripts/gate.sh` exited 0.
- Ordering: older docket versions reject this target, so skills sk-o52 starts writing it only after this is merged and installed on the desktop; far machines read the desktop's records through the desktop's docket.

## Merge Danger

**Door:** two-way

**Blast Radius:** hold records

🤖 Generated with [Claude Code](https://claude.com/claude-code)

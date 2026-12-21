## Summary

Tickets: docket-06e

Design: None: nothing a user sees changes.

Tests only. A coordinator twice got its "ready" line late or not at all for a ticket it had filed minutes earlier. The diagnosis found no fault in docket: the notice is not skipped for a coordinator's own tickets.

```text
owner approves a ticket
  docket checks the coordinator's state, then sends the line for that state
    coordinator changes state in between  → Herdr refuses the send
      docket retries about a second later
        build already visible by then     → no line (it is no longer needed)
        otherwise                         → one line, late
```

Three tests pin this, against unchanged product code: the line is sent to an idle filing coordinator; a refused send is retried once and not duplicated; a build seen before the retry cancels it.

Ruled out, each with a test: the filter that stops a coordinator being told about its own new ticket applies only to "needs your decision", never to "ready"; no startup or catch-up window treats a later approval as already notified.

## Evidence

- `scripts/gate.sh` exited 0: 588 window tests passed.
- The three new tests pass on the unchanged product code; that is the finding.

Nothing to try: no product change.

**Not verified:** that this is what happened in the two reported cases. The tests reproduce a mechanism that fits both; the exact order of events on that day was not recorded.

## Merge Danger

**Door:** two-way

**Blast Radius:** tests

🤖 Generated with [Claude Code](https://claude.com/claude-code)

## Summary

Tickets: docket-p9m.19.15
Design: None: nothing a user sees changes.

Publishing ticket records no longer puts those tickets "in review". A pull request counts as a ticket's review only when it's that ticket's build pull request, so a records pull request carrying a ticket's file no longer stalls its next build.

```diff
 open pull request -> which tickets are in review (ready --go, capacity, stalled)
   its branch belongs to the ticket's build     -> in review   (unchanged)
   its Tickets: line names the ticket           -> in review   (unchanged)
-  it changes tickets/<id>.md                   -> in review
-  its title or body mentions the ticket        -> in review
+  either of those alone                        -> not in review
```

The merge guard's `records_only` rules and the collision footprints are unchanged.

## Evidence

- **Before:**
  - `a_ticket_carried_by_a_records_pull_is_grantable` reported the carried ticket as `in_review`.
  - `a_build_pull_reviews_only_its_named_ticket` did the same for another ticket's file riding a build pull request.
- **After:**
  - The records-only ticket gets an actual grant in `capacity --json`.
  - A build pull request still reviews its own ticket, by branch or by `Tickets:` line.
  - The core and CLI slot, stalled and forge tests pass, and so does the gate at the head.
- **Not verified:** a live forge; the fake forge was used.

## Merge Danger

**Door:** two-way

**Blast Radius:** pickup

A pull request that names a ticket only in its title or body no longer marks it in review. Docket's build pull requests always carry a `Tickets:` line, so their tickets are unaffected.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

## Summary

Tickets: docket-nwi.45
Design: None: nothing a user sees changes.

A ticket that waited for a slot as a design round kept that job kind after its pick was approved. Its grant then named the wrong job and sent the coordinator the wrong launch. Now the wait becomes the build.

```diff
 slot read (after grant observation/revalidation, before ranking)
+  waiting design_round  and  the slot read sees an approved pick
+    -> journal the wait as after_pick   # replay, wait and grant agree; no duplicate record
   active design grant or running turn   -> keeps design_round
   stopped design build                  -> still needs slot ask … after_pick
   approved pick, no earlier job/build   -> joins as new (unchanged)
```

Reuses the existing history events and the `after_pick` wire value; no format change. `crates/docket-cli/src/slots.rs` supplies the current pick to the reader.

## Evidence

- **Before:** `a_waiting_design_round_changes_to_the_build_after_its_pick` got `(apple-sam, design_round)` where `(apple-sam, after_pick)` was expected. The test uses a real design report and owner answer in a scratch repo.
- **After:** the slot tests pass (70). Capacity reports `after_pick`, a separate process replays it without appending a second refresh, the grant is `after_pick`, and `ready --go` agrees.
- **Boundary tests:**
  - `an_approved_pick_with_no_earlier_job_joins_as_new_work`;
  - `an_approved_pick_does_not_rekind_a_live_design_grant_or_autojoin_after_it_stops`.
- The collision check and the gate pass at the head.
- **Not verified:** `verify-slots` (not on main); the collision model doesn't cover design rounds.

## Merge Danger

**Door:** two-way

**Blast Radius:** slot-grants

Only a waiting record's job kind changes. Grants, ranking and the lifecycle transitions are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

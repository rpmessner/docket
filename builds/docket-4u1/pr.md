## Summary

The window test `owner_unfixable_picture_offers_send_back` failed whenever it ran with an empty data folder, which made every PR's full gate fail. That test now runs in its own empty data folder, and it scrolls Send back into view before clicking it, as a person would. The window and Send back itself are unchanged.

```diff
 input_tests/pull_buttons.rs  owner_unfixable_picture_offers_send_back
-  runs in the ambient XDG_DATA_HOME
+  runs in the isolated-home runner (its own empty data folder)
+  reveal_work_target("Send back")   # the pane scrolls; at 1000×900 the footer (y=851) covered the button (y=839.5–867.5)
   click Send back
   assert the sent-back record is saved
```

Why it passed on a populated data folder: that folder already held a sent-back record for this exact fixture pull and head, so the assertion passed without the click.

Tickets: docket-4u1

## Evidence

- With the click removed, the test fails at `assert!(saved.is_some())` (control), so it now depends on the click.
- The focused test passes with an empty private data folder.
- `scripts/gate.sh` passes in full on Rust 1.101.0 with an empty private `XDG_DATA_HOME`, after merging main through #705. That's 1,143 window tests and every other gate step. It's the first full pass since the gate moved to Rust 1.101.
- `git diff --check` passes.

Nothing to try by hand: only a test changes.

## Merge Danger

**Door:** two-way.

**Blast Radius:** none. One test file.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

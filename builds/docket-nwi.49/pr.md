## Summary

Tickets: docket-nwi.49
Design: None: nothing a user sees changes.

A `[docket] Slot granted` notice no longer arrives labelled as sent by whichever coordinator's read made the grant. Herdr labels a message with the caller's terminal ID. Grant notices are now sent without it, so they arrive as plain `[docket] …` lines.

```diff
 Wake::Granted -> hc send <coordinator> "[docket] Slot granted: …"
-  inherits HC_TERMINAL_ID from the reading process   -> <hc from="<reader's terminal>">
+  HC_TERMINAL_ID removed for this send only          -> no sender wrapper
```

The notice text, recipient, delivery guard, grant timing and number of sends are unchanged. Other notices keep their sender behaviour.

## Evidence

- **Live Herdr 0.1.23 probe** between two scratch terminals:
  - with the inherited caller, the message arrived as `<hc from="…">[docket] …</hc>`;
  - with `env -u HC_TERMINAL_ID`, it arrived as `[docket] …` with no wrapper;
  - both passed the `working` guard;
  - no live coordinator received test traffic.
- **Before:** the fake Herdr recorded the reader's terminal (`t43`) as the sender.
- **After:**
  - `a_grant_notice_from_another_projects_read_comes_from_docket_once` passes, pinning the recipient, the exact text and a single delivery;
  - the slots tests pass (71);
  - the gate passed at the head.
- **Not verified:** delivery across machines.

## Merge Danger

**Door:** two-way

**Blast Radius:** grant-notices

Only the grant notice's send command loses the caller variable; the client, recipient checks, status guard and timeout are the same.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

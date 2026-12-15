## Summary

A repo whose only terminal labelled `role=coordinator` is dead or cannot receive notices is now covered by the live global coordinator, with a warning that names the dead terminal. Before, that one stale label made the repo unreachable and its notices went nowhere (seen on 2026-12-14 for three repos).

This branch is built on the park-project branch (pull request 145) because both change the same routing code. **Approve 145 first**; until it merges, the diff here also shows its changes.

```diff
 route for a checkout (crates/docket-core/src/coordinator.rs)
   one labelled terminal, reachable            -> own
-  one labelled terminal, not reachable        -> unreachable
+  one labelled terminal, not reachable
+    live global coordinator                   -> covered, with a warning
+    no global coordinator                     -> unreachable (as before)
   project parked                              -> silent (parked wins, unchanged)
```

```json
{"source":"covered","global_address":"t1","warning":"t5 cannot receive notices. Remove its role=coordinator label."}
```

The warning appears in `docket coordinator` (text and JSON), in `docket check` warnings, and on the window's coordinator line. The only JSON addition is the optional `warning` string on a covered route in this case; ordinary coverage omits it.

## Try it

After the coordinator installs this, run `docket coordinator` in a repo whose coordinator terminal has died while the global coordinator is live: it says covered and names the terminal to unlabel. Without such a repo at hand, from this branch:

```sh
cargo test -p docket-cli --no-default-features --locked --test coordinator blocked_coordinator
```

One passing test: the CLI against a temporary repo with a blocked terminal `t5` and a live global `t1`.

## Evidence

- **Before:** that CLI test got `unreachable` / "The coordinator cannot receive notices"; the core test got no address.
  **After:** both pass; the address is the global coordinator's.
- Also tested: no global coordinator (stays unreachable), parked project (stays silent), warning shown even with nothing pending.
- Gate: `scripts/gate.sh` exits 0 at this head, which contains the current integration tip (run by the build; nothing has merged since).

**Not verified:**
- The window's coordinator line with the warning was compiled and covered by tests, not looked at in a capture.
- Not tried against the three real repos that showed the problem.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Notices for a repo with a dead labelled terminal now go to the global coordinator instead of nowhere.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

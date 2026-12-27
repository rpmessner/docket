## Summary

A zbus security advisory published today (RUSTSEC-2026-0724) made `cargo deny` fail, so every docket gate failed. This updates zbus 6 to the fixed release and adds one narrow exception for zbus 5, which has no fixed release.

```diff
 Cargo.lock
-zbus 6.6.0, zbus_macros 6.6.0
+zbus 6.9.0, zbus_macros 6.9.0   (fixed release; adds zoter 0.3.0)

 deny.toml  [advisories]
+ignore RUSTSEC-2026-0724, only through
+  accesskit_unix@0.22.1, ashpd@0.13.13, atspi-common@0.13.0, atspi-proxies@0.13.0
+  (they pin zbus ^5; no patched 5.x exists)
```

Tickets: docket-geg

## Evidence

- **Before:** `cargo deny --locked check` exits 1: `zbus 5.19.0 — RUSTSEC-2026-0724`, `zbus 6.6.0 — RUSTSEC-2026-0724`, `advisories FAILED`.
- **After:** exits 0: `advisories ok, bans ok, licenses ok, sources ok`.
- **The exception hides nothing else:** with the old lock file and the new exception, the check still fails on zbus 6.6.0 (through ashpd 0.14.3, notify-rust and oo7). With the new lock file and no exception, it fails only on zbus 5.19.0.
- Full gate passed at 70d7d1a7: fmt, clippy, no-desktop, tests, deny, lint-floor, guard-text, script-tests, mac-tests.
- The owner approved the `deny.toml` change in docket-q-e76bf30922b1d6f5.

Nothing a user sees changes, so there is nothing to try.

## Merge Danger

**Door:** two-way

Revert the lock-file and deny.toml lines to undo it.

**Blast Radius:** small

The lock-file change touches only zbus 6 and the crates it needs. The remaining risk is the accepted one: on the session bus, a peer could cut docket off from D-Bus (accessibility, portals, keyring) until it restarts. Remove the exception when accesskit, ashpd 0.13 and atspi move to zbus 6.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

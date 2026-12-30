## Summary

`cargo deny check advisories` passes again. Two new advisories, RUSTSEC-2026-0740 (zbus) and RUSTSEC-2026-0741 (zvariant), failed it on main. This moves the D-Bus crates to their fixed releases in `Cargo.lock` only.

```diff
 Cargo.lock
-zbus 5.19.0 / 6.9.0        zvariant 5.15.1
+zbus 5.19.2 / 6.10.0       zvariant 5.15.2
+  and the patch releases that update pulls in (zbus_macros, zbus_names, zocket, …)
```

No `Cargo.toml` changes. `deny.toml` is unchanged: its RUSTSEC-2026-0724 ignore no longer matches anything, so cargo-deny only warns about it. Dropping it needs the owner's approval through the commit guard and can come later.

Tickets: docket-pec

## Try it

After this merges and docket is reinstalled, open the docket window as usual. It should open normally, with no change you can see. zbus carries accessibility, the file picker and the keyring.

## Evidence

- `cargo deny check advisories` passes on the branch. Before the latest main merges, these also passed: full `cargo deny --locked check`, formatting, lint floor, text guard and Python script tests.
- Workspace tests: 1,252 passed, 1 failed. The failure is main's known `owner_unfixable_picture_offers_send_back`.
- Clippy shows only main's existing Rust 1.101 findings, which docket-cc1 fixes.
- **Not verified:** opening a scratch window from this build. The builder's silent launch made no window, so the window and keyring paths are checked only by building, not by running them.

## Merge Danger

**Door:** two-way. Revert the lockfile.

**Blast Radius:** small. Patch releases of a transitive D-Bus dependency of the window.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

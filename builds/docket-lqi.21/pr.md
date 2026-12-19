## Summary

On macOS the docket window opened with the right layout and colours and no text anywhere (owner trial on work_mac). GPUI's Mac text renderer sits behind a feature that docket never turned on.

```text
gpui_platform_macos 0.3.0, src/platform.rs
  with    feature "font-kit"   text system = the real Apple one
  without feature "font-kit"   text system = a no-op, and it logs:
                               "compiled without the `font-kit` feature, so no text will be rendered"
```

```diff
 crates/docket-platform/Cargo.toml
   [target.'cfg(target_os = "linux")'.dependencies]
   gpui_platform = { features = ["wayland"] }
+  [target.'cfg(target_os = "macos")'.dependencies]
+  gpui_platform = { features = ["font-kit"] }

 crates/docket-window/src/prose.rs      monospace families tried for code in the reader
   JetBrainsMono Nerd Font, JetBrains Mono, DejaVu Sans Mono, Liberation Mono, Noto Sans Mono
+  Menlo                                 ships with macOS, where "monospace" is not a family
```

It also passes the head to `approve_pull` in the Answered filter test: the same one-line repair as in pull requests 139, 145 and 154 for a test that stopped compiling on the integration branch.

The lock file does not change. Linux builds are unaffected: the feature is requested for macOS targets only.

## Try it

On work_mac, in the docket checkout:

```sh
git fetch origin && git checkout fix/docket-lqi.21-mac-text && cargo install --path crates/docket-cli --locked && docket ui
```

The window should now show its text: tabs, ticket titles, buttons. Open a ticket with a code block in its body; the code should be in a monospace font.

## Evidence

- **Before:** owner's capture on work_mac: every label blank, shapes and dots only (not attached: it is a capture of a real window).
  **After:** not captured. No agent can open a window on a Mac; the owner's trial above is the check.
- `cargo tree --target aarch64-apple-darwin` shows `gpui_platform feature "font-kit"` now requested by docket-platform.
- Gate: `scripts/gate.sh` exits 0 on Linux. The hosted Mac build runs on this pull request.

**Not verified:**
- That text actually draws on a Mac. The cause is read from the dependency's source, which is strong evidence, but nothing has rendered it yet.
- The hosted Mac build compiles and runs tests without ever drawing to a screen, which is how this passed before. A check that would have caught it is not part of this change.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

A macOS-only build feature and one font name.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

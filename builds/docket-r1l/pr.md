## Summary

Docket gets an entry in the Linux app menu, and launching it a second time no longer risks a second window.

```text
docket ui install-launcher
  writes <XDG data home>/applications/docket.desktop
    Name=Docket, Exec="<absolute path of the installed docket>" ui, Path=<home>
  same content already there    -> nothing written
  a file there docket did not write -> refused, left alone
  not Linux                     -> says so and exits cleanly

docket ui  (from the menu or a terminal)
  no window open        -> open one (a lock covers two launches racing)
  a window already open -> ask Hyprland to focus it
    focus not available -> "A docket window is already open." and exit; never a second window
```

```diff
 crates/docket-platform/src/
+├── launcher.rs     # desktop entry text, install, startup lock, focus by window PID
 └── control.rs      # finds the running window (existing socket)
 crates/docket-cli/src/ui.rs   # `ui install-launcher`; second-launch rule before opening a window
```

## Try it

After this is merged and installed the coordinator runs `docket ui install-launcher` once for you. Then: open the Omarchy app menu, search **Docket**, choose it: the window opens. Close it and choose it again: it reopens. With the window open, launch Docket from another workspace: Hyprland should jump to the open window instead of opening a second one.

## Evidence

- **Before:** no launcher entry; `docket ui` twice opened two windows.
  **After:** entry text and the second-launch rule are pure functions with tests that failed first; `desktop-file-validate` passes on the installed file; a second install leaves the file untouched (same inode and timestamp); an unrelated file at that path survives a refused install.
- On Hyprland, launching the scratch entry twice on a silent workspace left exactly one window.
- Gate: `scripts/gate.sh` exits 0 on this branch merged with the integration branch (re-run by the coordinator). No lint table, guard or boundary test changed; `tempfile`, already in the lockfile, becomes an optional dependency of the platform crate.

**Not verified:** that the entry shows in the real app menu, and that focus actually moves to the open window: the build did not touch the real desktop. Both are checked on your machine after install.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Changes what `docket ui` does when a window is already open (focus or refuse instead of a second window), which also affects anything that relied on opening two. Needs a usable `XDG_RUNTIME_DIR`, as finding the window already did.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

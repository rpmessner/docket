## Summary

Tickets: docket-e8q
Design: docket-e8q docket-q-8aa392fa660f9733 85c7ce48acbecaff92a8f5b01532a841d6b2da38337fe4b957ee28bbd0e6b30d Standard menus
Visual change: docket-e8q/docket-menu: new docket menu (Hide docket ⌘H, Quit docket ⌘Q)
Visual change: docket-e8q/edit-menu: new Edit menu (Cut ⌘X, Copy ⌘C, Paste ⌘V, Select All ⌘A)
Visual change: docket-e8q/window-menu: new Window menu (Minimize ⌘M, Close Window ⌘W)

On the Mac, docket gets the standard menu bar, built from the shared shortcut table. Linux installs no menu.

```diff
 desktop start (macOS)
+  cx.set_menus(docket, Edit, Window)   # rows and chords from the shared shortcut table
 menu action -> shared shortcut handler (same path as the keys)
+  Minimize / Close Window target: active window
+    -> else frontmost docket window -> else the only window
+    (several unordered windows: no guess)
 Linux: unchanged, no menu
```

**Protected paths:**
- `guard/text-baseline.toml` goes from 0 to 1. That allows one scoped lint expectation on a manual `Action::build`, approved in docket-q-4b8febf242d9fe1d and docket-q-bdea460827b978d3.
- `scripts/mac/capture-menu-prototype.py` and `.swift` are new capture helpers. They save no pixels when another window overlaps the capture.

## Evidence

Captured: 6ee38e4a65850acb191ccfe78d667acd3f6b8841 22a33d9dfe59f10d644f1dc1b60de91bcacea443

Native macOS, dark theme, made-up data, taken by the Mac checks session with `scripts/mac/capture-menu-prototype.py` at the head above. No Before exists: the Mac had no menu bar. The Window menu's Fill, Center, Full Screen, Move & Resize and window list are rows macOS adds itself.

- **Before:** after Hide and unhide without clicking the window, Minimize and Close Window did nothing. In the headless test with no active window, Close Window failed ("Close Window left the window open").
- **After:** the same test passes, and Minimize reaches the window exactly once. `menu_bar::tests` (5) and `desktop::shortcuts::tests` (3, Linux Control mappings unchanged) pass. The gate passed at the head.
- **Mac, at the head:**
  - The Hide-then-unhide case passes: Minimize restored in 581 ms; Close Window took 117 ms, then exit.
  - Plain Close, Minimize and Quit pass.
  - The three menu captures pass.
- **Not verified:**
  - `scripts/mac/check.sh --full` fails on the Mac. The causes are a linker limit (docket-e7x.6, in progress) and a known macOS-only questions test (docket-vra), not this change.
  - Cut, Copy, Paste, Select All and every keyboard shortcut by hand need the owner on the Mac.

## Merge Danger

**Door:** two-way

**Blast Radius:** macOS-menus

Mac-only. A wrong menu target leaves a window open or unminimized; it never picks between several unordered windows.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

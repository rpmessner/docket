# docket-lqi.26 — Ticket D

## Summary

Visual change: Docket.app now carries Ticket D instead of the generic app icon. The Linux desktop entry uses the same artwork instead of `accessories-text-editor`.

- `55beebb3` generates the ten ICNS slots, eight PNGs and scalable SVG from the selected `stub` vector. The Mac installer copies `Docket.icns` into Resources before signing, names it in Info.plist and touches the installed bundle inside the existing rollback block.
- `65ebe1a7` installs `org.docketapp.Docket` in the user hicolor theme before publishing the managed entry and repairs missing icons on reinstall. `0d7de8b2` fixes the reinstall test's Clippy violation.

## Evidence

Captured: a660a81f1cc9f2ef82dfd91fafcdb0aa8bf3bfc0 → 0d7de8b2a677905c94bb00f2f812ec80ad251830

`builds/docket-lqi.26/evidence/manifest.json` lists mac and linux. The blank column means no Docket-specific art, not a screenshot of the old system fallback. After compares crops of `a609d56a` against PNGs decoded from a scratch-installed ICNS and the actual Linux user theme files on light and dark. The 64 px reference includes the Dock tray. `gtk-chooser.png` is a GTK 3 offscreen application chooser capture using the installed desktop entry, not a live Omarchy menu.

- Both regenerated study sheets compared to the pinned `stub.png` files with zero differing pixels (ImageMagick AE). Regenerating the assets left no diff.
- Mac installer test failed first on missing CFBundleIconFile. Four focused tests now pass, including three consecutive fake installs in a temporary home, all normal/Retina chunks and byte agreement with the PNGs.
- Five launcher tests passed. Ran the built CLI twice with scratch HOME and XDG_DATA_HOME. `desktop-file-validate` passed; all nine theme assets matched, inodes and mtimes stayed unchanged. GTK resolved sizes 16 through 512 directly. This host's hicolor index omits 1024, so GTK chose 512 for that request; the installed 1024 file matched separately.

## Review notes

### Standards
Clippy rejected assertions in a Result-returning test. Fixed in `0d7de8b2`, no lint exceptions. No other findings.

### Spec
No missing implementation found. Native Finder, Launchpad, running Dock, codesign and macOS cache refresh remain unverified on Linux. Request native Mac verification before closing; no Mac CI run here.

### Risk
No API or wire changes. Scratch refusal of an unrelated desktop entry left its contents intact and created no icons. The signing failure test retained the prior CLI. Linux writes are atomic per file, not transactional across sizes; rerun installation after an interrupted write. No open Critical or Important findings.

## Try it

- macOS: run `scripts/mac/install.sh` twice from a clean checkout. Inspect `~/Applications/Docket.app` in Finder and Launchpad, then open it and check the Dock. `plutil -extract CFBundleIconFile raw ~/Applications/Docket.app/Contents/Info.plist` should print `Docket.icns`.
- Linux: run `target/debug/docket ui install-launcher` after a normal build and look up Docket in the app launcher. Expect the punched gradient D on a dark tile.
- Regenerate: `python3 builds/docket-lqi.26/render.py --assets` with `rsvg-convert` installed.
- Native installers only: no preview unit, owner, URL, database, walkthrough, recording or video. No child terminals or scratch windows left open.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Final output: `text guard ok (1072 tests, 0 expectations)`; Python 10 tests OK, Mac Python 24 tests OK. `docket check` in the main checkout returned valid, no errors, unrelated claimed-ticket warnings. Branch clean. No push or PR.

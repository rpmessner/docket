---
id: docket-lqi.26
title: "Docket.app has no icon on macOS"
type: bug
status: closed
priority: 2
parent: docket-lqi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 312 (owner merged); installed and relaunched on the desktop at 22dd73b3."
---

## For you
Docket.app on a Mac has no icon of its own. In Finder, in ~/Applications and in Launchpad it shows the generic blank app icon. The installed bundle (from `scripts/mac/install.sh`) has no Resources folder and no CFBundleIconFile in Info.plist, and the repo has no icon artwork at all, so every Mac install looks this way. Checked on work_mac 2026-12-17: the bundle is ~/Applications/Docket.app built from 1f3b796e, and the one running Docket is that same bundle.

## How to check
After a fresh `scripts/mac/install.sh`, ~/Applications/Docket.app shows the Docket icon in Finder, in Launchpad and in the Dock while running, and Info.plist names the icon file. Reinstalling over an existing install keeps the icon (clear the icon cache if macOS shows the old blank one). The Linux desktop entry, if any, uses the same artwork.

## Visual change
Yes

## Notes
- 2026-12-17 user: 2026-12-17: design round retired; the icon render script with original vector artwork is kept on local branch design/docket-lqi.26-art (a660a81f, builds/docket-lqi.26/render.py). The build after the pick starts from it.
- 2026-12-17 user: 2026-12-17 docket-lqi.26-mac-1 on work_mac at c1a4db96 (after merge): builds, platform, core and window suites pass; disposable install passes (Docket.icns present and identical, CFBundleIconFile set, codesign --verify --strict passes, Finder icon API returns Ticket D). CLI suite failures match main and docket-lqi.28 (fake hc first-launch delay). Not checked: Launchpad, Dock, replacing an old-icon app.

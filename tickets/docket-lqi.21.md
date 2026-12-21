---
id: docket-lqi.21
title: "The docket window on macOS draws no text: GPUI Mac text renderer is not compiled in"
type: bug
status: closed
priority: 2
parent: docket-lqi
blocked_by: []
related: ["docket-lqi.2"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Fixed in pull request 155 (ea9ef12): font-kit feature for macOS plus Menlo. Verified on work_mac by the session there with the owner present: rebuilt at ea9ef12, cargo tree shows the feature, and a capture of the real window shows tabs, filters, cards, counts and footer text. Open: no hosted check draws to a screen, so a regression would again be caught only by eye."
---

## What happened
Owner trial on work_mac, 2026-12-14 (integration branch after pull request 149): the window builds and opens, layout and colours are right, and no text is drawn anywhere.

## Cause (read in the dependency source, not guessed)
`gpui_platform_macos` 0.3.0, `src/platform.rs`: without its `font-kit` feature it installs a no-op text system and logs "compiled without the font-kit feature, so no text will be rendered". docket-platform turns on `wayland` for Linux and nothing for macOS.

## Fix
- [ ] Turn on `gpui_platform`'s `font-kit` feature for macOS targets only
- [ ] Reader fonts: `prose.rs` picks from a Linux list and falls back to `monospace`, which is not a macOS family; choose a macOS monospace (Menlo) when none of the list is installed
- [ ] Hosted Mac build passes
- [ ] Owner sees text on work_mac

## Not covered
The hosted Mac build compiles and runs tests but never draws to a real screen, which is why this passed.

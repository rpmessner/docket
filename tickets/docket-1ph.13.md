---
id: docket-1ph.13
title: "Mac: Ask about this opens the chat but says it could not focus it"
type: bug
status: closed
priority: 2
parent: docket-1ph
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-21
closed: 2026-12-22
close_reason: "Merged as pull request 511: on the Mac, Ask about this finds Herdr when docket is opened from the Dock, where launchd's PATH lacks Homebrew."
stage: "end"
---

## For you
On the Mac, Ask about this opens the chat and brings it to the front in Herdr, instead of opening it and then saying it could not focus it.

## How to check
On work_mac, with Docket opened from the Dock or Finder (not from a terminal) and Herdr open: choose Ask about this on a question. The chat opens and Herdr shows it focused, with no "Could not focus the chat" line and no Retry chat button. Do the same with Herdr closed: the message still appears. Linux is unchanged.

## Visual change
No

## Details
Reported from owner chat, 2026-12-21 about 16:09 EST, with a capture from the Mac window: the question card showed "Retry chat" and "Could not focus the chat. Open Herdr and try again." The chat itself did open. The capture is not kept in the repo.

Lead, read from code at 87e8c8a9 and confirmed only on the Mac's file layout, not by reproducing:
- `focus_once` in `crates/docket-window/src/issue_chat.rs` runs bare `herdr-app do agent.focus` with no search path (`run(..., None, ...)`).
- On work_mac, `herdr-app` lives only at `~/.local/bin/herdr-app` (a link into `~/Applications/Herdr.app`). An app opened from the Dock or Finder gets the system default search path (`/usr/bin:/bin:/usr/sbin:/sbin`), so the command cannot be found. That is not exit code 1, so `focus_until` gives up at once with FOCUS_FAILED, which matches what he saw.
- Opening the chat works because the launcher is given an absolute path, and coordinator Start builds its search path from `docket_platform::herdr::desktop_path()` (`connection/start.rs`). `app_running` also passes that path.
- `show` in `crates/docket-window/src/machines/focus.rs` (Focus on a machine's coordinator) runs bare `herdr-app` the same way and probably fails the same way on the Mac. Check it and `machines/focus/paired.rs` in the same fix.
- Same class as docket-e7x.4 (cargo not found by the Mac updater under launchd). Related: docket-1ph.11 (chat buttons offered where the launcher cannot start a chat).

Reproduce on the Mac first and read the error before fixing. If the cause is the search path, resolve herdr-app once the way Start does and use it for every Herdr call the window makes; a spawn failure should also say that Herdr was not found rather than "Open Herdr".

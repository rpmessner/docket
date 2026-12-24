---
id: docket-1ph.15
title: "Desktop shows \"Issue chat unavailable\" on every screen: the window wants a launcher declaration nothing writes yet"
type: bug
status: closed
priority: 2
parent: docket-1ph
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-23
closed: 2026-12-23
close_reason: "merged #570 as 12579cc532342c47ba0bf1d88511fe48c7b8ae18"
stage: "end"
---

## For you
On the desktop, the window stops showing "Issue chat unavailable. Update Skills to install a newer coordinator-start, then reopen Docket." on every screen, and Chat about this works again, because the launcher this machine already has does start issue chats.

## Why now
Owner, 2026-12-23, with a capture of the banner on the docket tab: "i get this banner at the top fo the screen constantly now". It appeared after docket-1ph.11 merged (54b6bfd1 "Hide unavailable issue chat actions", fb113c28, 2026-12-22). Since then `LaunchSupport::read` (crates/docket-core/src/issue_chat.rs) treats the launcher as unable to start issue chats unless `~/.config/docket/consumer-contract/launcher.json` exists, declares `issue_chat: true` and names the resolved executable. Nothing writes that file yet: on the desktop the folder holds only guard-hook.json (from dotfiles). The skills half is sk-xr6.73 ("Declare dispatch's support for docket's consumer contract v1"), still in build. Meanwhile the desktop's coordinator-start (~/.local/bin, linked into the skills checkout) has `--issue TICKET` and starts issue chats; it worked before 1ph.11. So docket shipped the check before the declaration it reads existed, and the banner's advice ("Update Skills") cannot be followed: no skills update writes the file yet.

## Touches
How the window decides a launcher can start issue chats when no declaration exists (docket-core issue_chat.rs `LaunchSupport::read`, docket-window issue_chat.rs `launcher` and `issue_chat_notice`), and the banner text so it names something the owner can actually do. Coordinate with sk-xr6.73 so the declaration ships and the two halves agree on its fields.

## Leaves alone
docket-1ph.11's goal on the Mac: a launcher that really lacks issue chat still gets no Chat button and one clear notice. The consumer contract check in installers (docket-nwi.35).

## How to check
On the desktop, with the current skills and no launcher.json: no banner, Chat about this opens and focuses a chat. On a machine whose coordinator-start has no `--issue`: the notice shows and no Chat button. After sk-xr6.73 installs the declaration: still no banner on the desktop.

## Risk or cost
Small. The fallback must not reintroduce the Mac failure 1ph.11 fixed.

## Visual change
No

## Notes
- 2026-12-23 user: 2026-12-23 coordinator t5cg, from skills t5c8: also in scope, scripts/consumer_contract.py declaration_version (bf174c23) accepts only a one-pair {"version":N} file. Make it accept the full launcher.json shape sk-xr6.73 writes ({version, issue_chat, executable}, as LauncherDeclaration reads), so the installer doesn't count it as missing. sk-xr6.73 holds its merge until an installed docket reads that shape.

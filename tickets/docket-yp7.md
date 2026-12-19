---
id: docket-yp7
title: "Desktop window draws only black after installing 4b7b2769"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Not docket: an Omarchy update installed NVIDIA 620.85.02 over a loaded 620.73.04 module, so new windows rendered black. After the owner's reboot the module is 620.85.02 and the 4b7b2769 window draws normally (captured 15:16)."
---

## For you
After the desktop install of 4b7b2769 (binary 14:51 local, window launched 14:53 from the app menu), the Docket window on the desktop (Omarchy, Hyprland) shows only black. The process is alive and idle (main thread in ep_poll, 61 threads including llvmpipe workers, so Mesa software rendering is in use). Its event log shows a normal start: resizes to 1207x689, navigation to the dotfiles Dashboard and a reload in 539 ms, then nothing. A capture of the window region is solid black. The previous install rendered normally at 14:20. Merged since then: 318 (Pick buttons), 319 (expand button spacing), 320 (local updater core), 321 (Retina details), 322 (far grid picture click). Start by reproducing with the installed binary and bisecting those merges.

## How to check
On the desktop, the installed window from the app menu draws the Board and side pane as before, at its usual size, after a cold start and after a relaunch; a capture shows the normal UI. The offscreen captures from the build match the live window. Note whether llvmpipe or the GPU renders in both the good and bad builds.

## Visual change
No

## Notes
- 2026-12-17 user: [instruction a3eddacf2280] Owner (owner-chat, 2026-12-17 14:55 local): the desktop Docket window is blank (black) after the 4b7b2769 install. Urgent: the owner cannot use docket on the desktop. Diagnose first; if one of 318-322 caused it, revert or fix and reinstall; tell owner-chat t2hd. Also hold the my_mac install of the same commit until this is understood (work_mac already has 4b7b2769 installed but not relaunched).
- 2026-12-17 user: 2026-12-17 cause: not docket. Omarchy update at 14:18:47 upgraded nvidia-utils to 620.85.02 while the loaded kernel module is 620.73.04 (kernel log: 'NVRM: API mismatch ... 620.85.02 ... kernel module has 620.73.04'). New processes can't use the GPU and render black through llvmpipe; the 20811954 build is black the same way. A reboot loads the matching module. Reinstalled 4b7b2769.

---
id: docket-jaj
title: "Run a project's chat or coordinator in agy"
type: feature
status: closed
priority: 2
parent: null
blocked_by: ["docket-6gu"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-29
closed: 2026-12-29
close_reason: "Merged in #702"
---

## For you
You choose agy for a project's chat, and later its coordinator, in the model settings, and docket starts it there.

## Why now
The owner asked on 2026-12-24 to use any of agy, Codex or Claude Code for coordinators, chats and builds, and on 2026-12-29 "so how do I change the coordinator from claude code to agy?". Today there is no way: docket's coordinator and chat model settings accept only Claude Code models, and the launcher only knows Claude Code and Pi.

## Touches
- The coordinator and chat model settings, which would list agy models
- Starting, resuming and focusing those sessions, moved into docket instead of adding to the launcher script
- The safety guards for agy sessions that are not builds

## Leaves alone
- Builds, which can already use agy
- Which tool is used by default: Claude Code

## How to check
1. Choose an agy model for a project's chat and start it: it opens in agy, reads its role, and can file a ticket.
2. The guards refuse the same commands there as in Claude Code: a bare rm, a push to main, and a merge without Approve.
3. Close its terminal and start it again: the conversation continues.
4. A finished build and an answered question both reach it.
5. Then the same four checks for a coordinator, on one project.

## Risk or cost
Medium to large. A coordinator can push and merge, so the guards have to be proven first. Per sk-0kq.4 (accepted 2026-12-24), agy runs chats first and coordinators only after that.

## Visual change
Yes

## Details
Refusal: `valid_choice` in `crates/docket-core/src/settings/model_defaults/catalog.rs` allows only `claude` for `Coordinators` and `Chats`. Launcher: `skills/dispatch/scripts/coordinator-start` takes `--agent claude` or `pi`; do not extend it (no additions to workflow scripts). agy 1.6.4 has `--model`, `--prompt-interactive` and `--conversation` for resuming. sk-0kq.10 (moving a session between tools) is related, but a fresh session does not need it.

## Notes
- 2026-12-29 docket: Backlog: Deferred by request
- 2026-12-29 user: The chat half is now docket-6gu, approved and first. This ticket is the coordinator half: start it as soon as docket-6gu has merged and its four checks pass.
- 2026-12-29 user: Coordinator t109m, 2026-12-29: depends on docket-6gu (agy chats first, per its Leaves alone and sk-0kq.4). Did not start the 16:09 design-round grant; it reruns once docket-6gu lands.

---
id: docket-6gu
title: "Run a project's chat in agy"
type: feature
status: closed
priority: 1
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-29
closed: 2026-12-29
close_reason: "Merged in #694"
---

## For you
You choose an agy model for a project's chat in the model settings, and docket starts the chat in agy.

## Why now
Asked for by the owner on 2026-12-24 ("i'd like to be able to use any one of agy/codex/claude for coordinator/chat or builders") and again on 2026-12-29. It was planned and then never built.

## Touches
- The chat model setting: accept and list agy models
- Starting, focusing and resuming that chat, in docket itself
- The safety guards for an agy session that is not a build

## Leaves alone
- Coordinators, which follow as soon as this works (docket-jaj)
- Builds, and which tool is the default
- The layout of the settings page and the chat button

## How to check
1. Choose an agy model for dotfiles' chat and start it from docket: it opens in agy, knows its role and can file a ticket.
2. It is refused a bare rm, a push to main and a merge without Approve, the same as in Claude Code.
3. Close its terminal and start it again: the conversation continues.
4. Answer a question it asked: the answer reaches it.

## Risk or cost
Medium. The guards must hold before it is offered in the setting.

## Visual change
No

## Details
`valid_choice` in `crates/docket-core/src/settings/model_defaults/catalog.rs` allows only `claude` for chats. The existing model list gains agy entries; nothing else on screen changes. Start agy through `hc` from docket; do not add to `skills/dispatch/scripts/coordinator-start`, and do not start by writing a research note or a spec. agy 1.6.4 has `--model`, `--prompt-interactive` and `--conversation`. The agy guard for builds is `pi/house-guard/agy-hook.py` in skills.

Build this ahead of other new docket work.

## Notes

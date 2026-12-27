---
id: docket-n0r.15
title: "Choose the default model for builds, coordinators and chats"
type: feature
status: closed
priority: 2
parent: docket-n0r
blocked_by: ["dot-95t"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-26
closed: 2026-12-27
close_reason: "Model defaults page and command for builds, coordinators and chats; merged in #627"
stage: "end"
---

## For you
You choose the default model for builds, for coordinators and for chats in one place, and the next session of that type starts on it.

## Why now
You asked for this on 24 December and again on 26 December. The larger plan (skills sk-0kq) also covered moving running sessions between tools and tracking usage, and has not reached you. This is the part you need first.

## Touches
- A small settings page in the docket window with three choices
- A command that shows and sets the same three choices
- How builds, coordinators and chats pick their model when they start (a linked change in skills)

## Leaves alone
- Sessions already running
- Fallback when an account hits its limit, which works as today
- Choosing a model for one build, which still wins over the default
- Usage tracking, and stopping a session to resume it on another model

## How to check
Set chats to a different model, start a new chat, and see it running on that model. Do the same with a build.

## Risk or cost
Small to medium. A model that is missing or limited on this machine must not stop a session from starting.

## Visual change
Yes

## Details
The defaults settled in skills sk-0kq.4 are the starting values, with the owner's rule of 2026-12-26: mid-tier GPT or Google models for builds, top-tier ones only when truly needed.

- [ ] Three choices: builds, coordinators, chats. Each lists only models this machine can start for that kind of session
- [ ] Only the owner can change them; agents are refused
- [ ] A chosen model that is limited or missing falls back as today, and the page says so
- [ ] A harness without guards for coordinators or chats is not offered there (skills sk-0kq.2)
- [ ] Pictures first: everyday, saving failed, a limited model, a missing model, wide and narrow

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
- 2026-12-26 user: Report r2 reviewed: page, command, fallback and guard all good; final gate passed at 269fce3d. The entry row sits on today's Projects menu, while the owner picked it on the new menu (docket-n0r.5, reviewed, not merged). Plan: after docket-n0r.5 merges, one fix round moves the entry onto the new menu and recaptures entry-1600, then publish. Skills sk-04s.15 reads docket model-defaults show --json as relayed (shape confirmed in report-r2).
- 2026-12-26 user: Coordinator: tip-merge's conflict round (consumer_contract.json, mechanical) counted as fix round 2 and stepped the build up to Astra automatically. Not a returning problem; any further round goes with --model openai-codex/gpt-6.2-sol.

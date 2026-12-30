---
id: docket-euh
title: "Controls that look like what they do"
type: epic
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-1d6","docket-8xg","docket-boo"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-27
closed: 2026-12-29
close_reason: "All tickets closed"
---

## For you
Buttons, dropdowns, tabs and links each look different, and each row or card shows one button, with the rest behind "⋯".

## Why now
You wrote that "the dropdowns, buttons and tabs all look very similar; lots of buttons too". Today one function draws nearly all of them as the same box.

## Touches
- The shared controls, and so every screen
- Which actions show as buttons on rows and cards

## Leaves alone
- What each action does, and which ones ask you to confirm
- Colours, fonts and icons
- Board and Timeline, beyond what the shared controls bring

## How to check
Use docket for a normal day. You can tell what a control does before clicking it, and you never have to hunt for an action.

## Risk or cost
Medium. It touches every screen, so each step has before and after pictures.

## Visual change
Yes

## Details
Goal, decisions and checks are in the spec. Home (docket-boo) and Triage (docket-8xg) do not wait for this epic, and it does not wait for them: whichever comes second uses what is there.

Spec: `docs/specs/controls.md`. Design pack: `docs/specs/controls.design.md`. Both approved in docket-q-5d7ea5343b7721c1; this breakdown in docket-q-7997cd0246ae714d. Look picked in docket-q-9fa0be42c5d96b9d: buttons from B, dropdowns from A. One button and a menu picked in docket-q-5360b17cf11d0d0d. Mockup: `~/.cache/owner-chat/control-mockups/index.html` ("Every control" shows each kind and state).

## Notes
- 2026-12-27 docket: Backlog: Deferred by request
- 2026-12-27 user: [instruction 3fc719506d29] Owner started a plan in chat on 2026-12-27 ("Start the plan"): five real tickets try a short set of rules in place of the fixed build route (skills ticket sk-biw). docket has four of them: docket-n0r.17 (small fix), docket-8xg.2 and docket-euh.3 (features), docket-euh.2 (visible change). When each one becomes ready in its normal order, build it with ~/dev/utils/skills/builds/sk-biw/coordinator.md and give its agent ~/dev/utils/skills/builds/sk-biw/builder.md, not launch.py or closeout.py. Read both guides before the first start. Do not move these ahead of other work or lift any hold for them. Design picks already on record count. Every other docket build, including Home, Triage and project settings already under way, keeps the route it has. Also: file no new workflow-script tickets, and leave docket-q9m.3 to .6 unstarted until the owner decides after the trial. If a guard refuses a step in the guide, stop there and note the exact refusal on sk-biw.
- 2026-12-27 user: [instruction 3fc719506d29 acting] reading sk-biw coordinator.md and builder.md; trial tickets n0r.17, 8xg.2, euh.3, euh.2
- 2026-12-27 user: [instruction 0f5d44e14c5e] This replaces 3fc719506d29. The owner accepted sk-q-e51ad686ef1163be on 2026-12-27: delete the workflow scripts now, and drop the five-ticket trial. Every new docket build now uses ~/dev/utils/skills/builds/sk-biw/coordinator.md and builder.md, not launch.py or closeout.py. Builds already running may finish on closeout.py; wake them with hc send. Tell t82n when the last one has merged, so the publishing scripts can go. The verify-launcher skill tests the launcher, so delete it with the launcher. File no new workflow scripts, checks or guards; read "Build it into the tool" in ~/dev/AGENTS.md. Docket code that reads loop.md stays until nothing running writes one.
- 2026-12-27 user: [instruction 0f5d44e14c5e acting] new builds on sk-biw guides; running builds finish on closeout.py
- 2026-12-27 user: [instruction 3fc719506d29 done] replaced by 0f5d44e14c5e

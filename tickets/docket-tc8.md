---
id: docket-tc8
title: "Start and Focus launch both coordinator and chat, and Focus goes to the chat"
type: task
status: closed
priority: 2
parent: null
blocked_by: ["sk-mdw"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-16
closed: 2026-12-16
close_reason: "Merged as pull request 278. Owner trial: Focus on dotfiles opened a new chat tab; verified one owner-chat session (t2cs) in the dotfiles space in a tab named chat, and still one dotfiles coordinator."
---

## For you

Start and Focus on a project's coordinator line start both sessions, the coordinator and your chat session, and Focus brings you to the chat session, here and on another machine.

## Why now

Your words, 2026-12-17: "when we focus a terminal session in docket now, I'd like for us to launch both coordinator and chat sessions ... and when we focus, we should focus the chat session; also we should make sure that the tabs get renamed in their spaces to specify what the role of that attached agent session is". The skills launcher already has a paired mode, but not for Focus or for another machine, so docket never uses it.

## Touches

- Docket's local Start and Focus (`crates/docket-window/src/connection/`) call the launcher's paired mode, and Focus targets the session labelled role=owner-chat.
- Start on another machine (`crates/docket-core/src/remote/coordinators.rs`) asks for the pair and records both addresses; Focus there shows the chat terminal here.
- Depends on the skills launcher change (paired mode with Focus and with another machine, and tab names by role), filed by the skills coordinator.

## Leaves alone

- Notices and build reports still go to the coordinator, never to the chat session.
- Naming the tabs is the launcher's job, not docket's.
- What the chat session may do (the skills chat.md rules).

## How to check

With a fake launcher and fake Herdr: Start runs the paired launch and records both addresses; Focus focuses the chat session and starts the pair if either is missing; notices still go to the coordinator; on another machine Start returns both and Focus shows the chat terminal here. Then your trial: press Focus on a project with neither running, and you land in the chat tab, with a coordinator tab beside it, each named by role.

## Risk or cost

Two agent sessions per project instead of one while both are open. If the chat session is missing and starting it fails, Focus must still reach the coordinator and say why, rather than doing nothing.

## Visual change

No

## Notes
- 2026-12-16 docket: Backlog: Deferred by request
- 2026-12-16 user: Launcher side is skills sk-mdw. Reply shapes agreed 2026-12-17: '--pair --headless --json' prints {"coordinator":{"address","role":"coordinator"},"chat":{"address","role":"owner-chat"}}; without --pair it stays {"address"}. '--pair --focus --expect ADDRESS' requires ADDRESS to be the repo's live coordinator, starts chat in the same space if missing, focuses chat. Tabs named 'coordinator' and 'chat'. Exit codes unchanged.
- 2026-12-16 user: Merged as pull request 278 at b644ff4; installed and relaunched here; the paired Start and Focus are the owner's trial.

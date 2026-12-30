# From idea to done

How an idea becomes something you can use, who does each part, and what the board shows on the way.

**Status:** still being talked through. Nothing gets built from this page until the open list is settled or you say it's good enough. Last updated 2026-12-30.

## What you want

- "one kanban board that behaves like one, and everything else flows downstream from that"
- Tickets all start in the backlog, with no "go" decisions and no hidden states.
- To be walked through the design of a feature and agree on it before tickets exist.
- Nothing important lost in a long chat log.
- Plain words, not ticket numbers.
- No approval step on your personal projects.
- More work running at once, and less waiting.
- No scripts gluing the tools together.

## How it works

```text
 you + chat              the board                              you
┌────────────┐   ┌──────────────────────────────────────┐   ┌────────┐
│ talk it    │   │ Backlog → Ready → In progress        │   │ use it │
│ through on │ → │                    → Review → Done   │ → │        │
│ one page   │   │      (Blocked: says why, in a line)  │   │        │
└────────────┘   └──────────────────────────────────────┘   └────────┘
   design             building, run by the factory
```

1. **Design happens in conversation.** Each feature has one page like this one. It starts when the conversation starts and changes as things are settled.
2. **One Backlog card links to the page.** It's a bookmark. Nothing is built from it.
3. **When we agree, the work is split up** and goes on the board.
4. **The factory does everything after that:** pictures if they're needed, building, review, checks and merge.
5. **It's done when you can use it,** checked against this page.

## Decided

| Decision | Why | When |
|---|---|---|
| Design is a conversation. The factory takes over once we agree. | Cards and documents hid the choices that mattered. | Dec 30 |
| One page per feature, with one Backlog card linking to it. | Decisions, sketches and open questions were getting lost in chat. | Dec 30 |
| The board replaces Home and Triage outright. There is no switch and no old flow beside it. *Replaces: keep the old pages until each project switches (Dec 29).* | Two flows at once made no sense, and it left the finished board turned off. | Dec 29 |
| The "Planning you're doing in chat" state is gone. | It isn't something a ticket can be in. | Dec 29 |
| The board has to work at your usual window size, with little scrolling. | The last Home page showed columns only in a very wide window. | Dec 29 |

## Still open

1. **Who moves a card from Backlog to Ready?** It's being built so only you can. Suggested instead: if you asked for it and we've agreed on the design, agents move it. If an agent thought of it, it stays in Backlog until you move it.
2. **What needs a page?** Suggested: anything bigger than a small fix. A small fix goes straight on the board.
3. **What are cards for?** Suggested: only when you're away, or when a running build needs an answer.
4. **Who looks before you do?** Suggested: the factory opens the running screen and critiques it before you see it. That step is missing today.
5. **Who checks that it's done?** Suggested: the factory compares what you can use with the page before the card reaches Done. That step is missing too.
6. **What must foreman get right before it takes over?** Its second trial failed. It got stuck when you set a question aside, never heard when a pull request was sent back, let two agents edit the same files, and sent you questions that weren't worth your time. Coordinators also still got some of its messages.
7. **What happens to coordinators once foreman runs builds?** Not discussed yet.
8. **How do personal projects skip approval?** Today it depends on a setting for each project that only you can change, and the factory file still asks for your approval on every merge.

## What I'm assuming

You haven't said these. Correct any that are wrong.

- The six columns are Backlog, Ready, In progress, Review, Blocked and Done.
- Big features are a way to filter the board, not cards on it. *An earlier page you accepted gave them their own card.*
- Cards move themselves after Ready. You only step in when one is Blocked.
- A merge that needs your approval shows as Blocked, because it's waiting on you.
- When the board arrives, anything parked, paused or unclear lands in Backlog, and nothing starts by itself.
- Within Ready, order comes from the card's priority, then the order of your projects.

## Sketches

| Sketch | State |
|---|---|
| Full-width board with every active column side by side. Backlog and Done fold to thin strips. | Being built. You haven't been shown the finished screen. |

## Being built now

The board, replacing Home and Triage in every project. The first item on the open list could still change how it behaves.

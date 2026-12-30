# From idea to done

How an idea becomes something you can use, who does each part, and what the board shows on the way.

**Status:** still being talked through. Only the parts under "Being built now" are being built. Last updated 2026-12-30.

## The whole thing

```text
 1 Talk it through  →  2 Board  →  3 Build  →  4 You use it
   one design page     board       foreman     "done" means
   whole, then parts   graph       and checks  you can use it
                       cards
   agreed              looks       we are      not started
                       agreed      here
```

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
| The board looks like the picture you were shown: four columns side by side, with Backlog and Done as thin strips. | You looked at it and said it's good. | Dec 30 |
| The graph answers one question: what is holding up what? See [The graph](#the-graph). | You saw the sketch and said yes. | Dec 30 |
| What a card shows when you open it mostly stays as it is. | You like how it works now. When cards appear is the problem. | Dec 30 |
| A design starts with the whole on one screen. Then we take one part at a time, shown in its place, and go back to the whole for your yes. You never approve a list of tickets. | You were getting isolated pieces with no larger picture, or a whole epic on one card. | Dec 30 |
| A card appears only when work can't go on without you, right when that happens. It says which part of the whole it's about, and doesn't come back once answered unless something changed. | Cards came too early, too late, or twice. | Dec 30 |
| Order of work: foreman replaces the coordinators first, then the skills are changed to fit, then the interface. | You set this order. The board build was already running; the graph waits. | Dec 30 |
| The "Planning you're doing in chat" state is gone. | It isn't something a ticket can be in. | Dec 29 |
| The board has to work at your usual window size, with little scrolling. | The last Home page showed columns only in a very wide window. | Dec 29 |

## The graph

- It uses the board's cards, words, colours, project menu and epic menu.
- It shows only cards that wait on something or hold something up. The rest are a count at the bottom that leads back to the board.
- Work on the left finishes before work on the right can start. "Holds up 4" counts everything further along the chain.
- Titles show in full, without ticket numbers.
- Picking a card lights up everything it waits on and everything it holds up. The rest fades.
- Dragging and zooming stay, for big projects.
- The separate epic map, the arrows between epics, the row of counters and the symbol key go away.

## Still open

1. **Who moves a card from Backlog to Ready?** It's being built so only you can. Suggested instead: if you asked for it and we've agreed on the design, agents move it. If an agent thought of it, it stays in Backlog until you move it.
2. **What needs a page?** Suggested: anything bigger than a small fix. A small fix goes straight on the board.
3. **Who looks before you do?** Suggested: the factory opens the running screen and critiques it before you see it. That step is missing today.
4. **Who checks that it's done?** Suggested: the factory compares what you can use with the page before the card reaches Done. That step is missing too.
5. **How does the switch to foreman happen?** Suggested: foreman runs a few real tickets with no coordinator helping. If that works, every project moves over and the coordinators close.
6. **What may the chat do itself?** Suggested: move cards and stop builds when you ask, without passing notes to anyone. It never approves for you.
7. **How do personal projects skip approval?** Today it depends on a setting for each project that only you can change, and the factory file still asks for your approval on every merge.
8. **Should ticket numbers be hidden until you open a card?** Suggested: yes.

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
| [The board](https://github.com/rpmessner/docket/blob/fe01c55d56a9779824a16517a892120d4f8ecf9a/docket-uba.2/board-972/build-after.png?raw=true) | Picked. |
| [The graph](idea-to-done/graph.png), and [with a card picked](idea-to-done/graph-picked.png) | Picked. |

## Being built now

- **The board,** replacing Home and Triage in every project. The first item on the open list could still change how it behaves.
- **Foreman taking over the coordinators' jobs.** You asked for it to go ahead on Dec 30. It stays off for everyday work until it has run real tickets on its own.
  - Its lead agent answers builders' small questions, and only one agent edits at a time.
  - It carries on when you set a question aside or send work back.
  - It saves ticket changes in git, installs new versions, then closes the ticket.
  - Coordinators stop getting messages about its builds.

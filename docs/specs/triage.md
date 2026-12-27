# Triage: choose what goes first, and pause the rest

Status: approved by the owner on 2026-12-26 (docket-q-31b764eee673995b). Ticket: docket-g4i. Design pack: [triage.design.md](triage.design.md). Builds on [home.md](home.md).

## Goal

Triage replaces Timeline. On one page the owner says which epics and tickets go first, pauses others, and sees what is holding up the ones that go first.

## Why

The owner gets little from Timeline and asked for a view that answers "what's blocking the things I want done first from moving forward" and lets them "make and drive those determinations". Today they can't:

- Nothing in the window says "this first". A ticket's priority is the fifth rule in the start order, except P0, and the window can't change it.
- Only a ticket that is ready to start can be held. On 2026-12-26 the owner paused 33 tickets. Docket refused to hold the blocked ones, so the pause had to be faked with extra blockers.
- Move to Backlog does pause blocked work, but it removes the owner's approval and puts the ticket back in Work approvals.

Success: the owner sets an order and a pause without asking an agent, and one look says what each first choice waits for and whether that is them.

## Non-goals

- Replacing Home. Home says what is happening; Triage is where the owner changes it.
- Changing Graph, which keeps the full dependency picture of one epic.
- Changing a ticket's priority field, its blockers or its text.
- Guessing when something will finish.
- Stopping a build that is running.

## Decisions

Marked (user) where the owner decided, in docket-q-db5bb66eb61e8e7a (layout B, three columns) and docket-q-2fba3e55c4d129a1 (the rules), and (agent call) where the agent chose a detail.

### Do first

1. (user) The owner can put an epic or a ticket on a list called First, and order it. The list covers all projects.
2. (user) A place on the list covers everything that has to finish before it, in any project, including blockers of blockers.
3. (user) When a slot is free, docket gives it in this order: work whose build has already begun, as today; then the First list, top to bottom; then today's order. A P0 ticket that isn't on the list comes after it.
4. (user) Each project keeps its one guaranteed slot, as today, and project limits still apply. Within its own guaranteed slot a project also follows the First list.
5. (user) Doing something first doesn't approve it. If it, or something it waits for, isn't approved, the page says "Needs your approval" and links to Work approvals.
6. (agent call) A closed ticket or epic leaves the list by itself.

### Pause

7. (user) The owner can pause an epic or a ticket, whether it is ready, blocked or not approved yet. Nothing new in it starts until it resumes. Pausing an epic covers tickets added to it later.
8. (user) Approval stays. Resuming needs no second approval.
9. (user) A build that has begun carries on to the end, including fix rounds, review and merge. A slot that was given but not started goes back.
10. (user) A pause lasts until the owner resumes it, or until a ticket or epic they choose is done. It then ends by itself.
11. (agent call) Something is first, paused or neither, never both. Choosing one ends the other. A ticket inside an epic can be first while the epic is paused; that ticket then runs and the rest of the epic stays paused.
12. (user) Pausing something a first choice needs is allowed. Before the owner confirms, the page names the first choice it holds up. Afterwards that choice shows "You paused this" with Resume.
13. (agent call) Moving to Backlog still removes approval, and also takes the ticket off the list and ends its pause.

### What holds up a first choice

14. (agent call) The reason is the end of the chain, by the rule Home uses (home.md, decisions 16 to 18), except that a pause ends the chain where the owner set it.
15. (agent call) Reasons the owner can act on come first: paused, in Backlog, needs approval, a question, step or pull request. Then other work, most held up first. The first two show on the card itself, so the owner doesn't have to click to see them, with "and N more".
16. (agent call) Clicking a reason goes to what deals with it: a paused or Backlog item is selected, with Resume or Bring back; anything else opens its ticket, question, step or pull request.

### What depends on it

17. (agent call) Selecting a card shows it in a strip under the columns, with what it waits for on the left and what it holds up on the right, each with a count of tickets. A paused card that holds up a first choice says so on the card.
18. (agent call) Before a pause, the page says how many tickets won't start, how many running builds will finish, and what else will wait.

### The rest of the page

19. (user) Three columns: First, in the owner's order; In turn, in project order; and Paused. (agent call) Each card is an open epic or standalone ticket. The owner drags a card between columns or uses the buttons in the strip: Do first or Not first, Pause or Resume, and the arrows for order. Everything works from the keyboard. A drag to Paused asks the same question as the button. In a narrow window the columns stack and the strip stays at the bottom. A ticket inside an epic is reached by opening the epic, and can be put first or paused from there or from its own page.
20. (user) Age shows as plain text on each card, counted from the day the ticket was filed. Nothing is sorted or coloured by it.
21. (agent call) Every change offers Undo in place.
22. (user) Timeline goes away. Move to Backlog and Close as stale move to a menu in the strip. Still wanted leaves the window, since its only job was to reset Timeline's idle count. `docket triage` keeps all of them.
23. (agent call) On another machine's tab the page can be read, and shows that machine's own list. Changing it there waits for a later ticket.

### For agents

24. (agent call) Only the owner can put something first, pause or resume. Agents are refused, as they are for approval.
25. (agent call) `docket ready --go --json` and `docket stalled --json` say when a ticket is paused, by which epic or ticket, and until when. A paused ticket is never offered for a slot and never counted as stalled.
26. (agent call) The code moves paused on 2026-12-26 become real pauses, until the runner work (`fm-0v5.13`) is done, and the blockers that stood in for them are removed. The owner confirms this on a card when it is time.

## Rules

Checked with a model in the design pack:

- Nothing new starts while it is paused.
- A pause never stops a build that has begun.
- A pause never removes approval.
- Nothing is both first and paused.
- Paused work doesn't hold a slot it hasn't used.
- A ticket in Backlog is neither first nor paused.
- A first choice held up by a pause says so.
- Finished work is neither first nor paused.

## What the page says

| State | What shows |
| --- | --- |
| First read | "Reading tickets and builds…" with grey bars |
| Nothing first | "Nothing is first, so docket picks the order. Drag work here, or select it and choose Do first." |
| Nothing holds up a first choice | "Nothing is holding this up." |
| Nothing paused | "Nothing is paused." |
| No open work | "No open work. New tickets show here once they're filed." |
| A project can't be read | "Can't read foreman's tickets, so work that waits for them may be missing here. Do first and Pause still work for other projects." and Try again |
| A change can't be saved | "Couldn't save that. Nothing changed." and Try again; the card goes back to where it was |
| Tickets wait for each other in a circle | "Waiting for each other", listing them |

## Checks

1. Put a blocked ticket first. The next free shared slot goes to something it waits for, ahead of a P0 ticket that isn't on the list.
2. With a First list full of docket work, a project with nothing running still gets its one slot.
3. Pause an epic with one build running, one ticket ready and one blocked. The build finishes and merges. The other two don't start, even after the blocker closes. All three keep their approval.
4. Pause something until a ticket is done, then close that ticket. The work can start again without anyone doing anything.
5. Pause something a first choice needs. The warning names it, and the choice then shows "You paused this" with Resume.
6. An agent that tries to put work first or pause it is refused, and nothing changes.
7. On a day with 150 open tickets, the page opens no slower than the Board did.

## Order of work

(user) Triage needs one state for every ticket and the real cause of each block, which are the first three Home tickets (`docket-boo.1` to `.3`). Then: pause and its rules, First and the start order, the page, and last the removal of Timeline. Pause comes before the page because it is useful from a ticket's own page straight away.

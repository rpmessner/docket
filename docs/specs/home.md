# Home: what's building, on deck and blocked

Status: approved by the owner on 2026-12-26 (docket-q-db6e47c0565b684f). Ticket: docket-aub (wayfinder map). Owner answers: docket-q-dbb233d3e8d8656d (what the page is), docket-q-ba5d387fc89e62c5 (groups and lines), docket-q-60d972c9905a2085 (layout B), docket-q-0d98a4b4cf0e6ddf (the rest of the Board). Research: docket-aub.1 (`builds/docket-aub.1/report.md`). Design pack: [home.design.md](home.design.md).

Once built, this replaces [status-vocabulary.md](status-vocabulary.md) and the Board parts of [docket.md](docket.md).

## Goal

The Board becomes Home: one page, for a project or for all projects, that shows what is stuck, being built, being finished, on deck and blocked, with a reason for each, and how every epic and standalone ticket is doing.

## Why

The owner asked for "a better view, or a reorganization fo the existing views that can help present the information of *what's building*, *what's on deck*, *what's being blocked* and overall status of the epics and standalone work being done that will be the kind of 'home page'". The day before, the owner had to ask in chat several times whether work was stalled, because the window did not say. Docket's views also disagree about the same ticket, and show pull requests the owner has already approved as still waiting for approval.

Success: the owner can tell from one look whether work is moving, and if it isn't, what it waits for and whether that is them.

## Non-goals

- Changing how docket picks the next build, or how holds, claims and build stages are decided.
- Answering or approving from Home. That stays in the Decisions tabs.
- Changing List, Graph and Timeline beyond the words and marks for a ticket's state.
- Showing what an agent is doing at this moment, or when it will finish.
- Anti-goals, each a failure even if the rest works: Home and another view name the same ticket differently; a reason or time is guessed; an approved ticket that isn't moving appears nowhere; the page asks for an approval already given; the old Board stays beside Home.

## Decisions

### One state per ticket

1. (user) Every view uses the same words: Building, Finishing up, On deck, Blocked, Stuck and Done. A ticket the owner has not approved says "Needs your approval". Backlog stays a place, not a state. "Ready", "Slot wait", "Coordinator handoff" and "Stalled" go away as words in the window.
2. (agent call) Docket works out a ticket's state in one place, with its reason, its cause and the times it knows. Home, List, Graph, Timeline, the open ticket and the footer read that answer and add no rules of their own.
3. (agent call) The first line that matches decides:

   | # | What docket sees | State | Reason shown |
   | --- | --- | --- | --- |
   | 1 | the ticket is closed | Done | the day |
   | 2 | the ticket is in Backlog | none, it is in Backlog | |
   | 3 | its hold or question can't be read | Blocked | "Its hold can't be read" or "Its question can't be read" |
   | 4 | an agent is working on it at the design, build or fix stage, or with no stage recorded, and row 6 does not apply | Building | time and round, once known |
   | 5 | a recorded wait that is still open: a hold, a question, a step, a design pick, or a pull request waiting for Approve | Blocked | what it waits for |
   | 6 | its build failed, died, hit a usage limit or stopped at a prompt, or a check has run or waited its turn for over 45 minutes (today's limit) | Stuck | which one |
   | 7 | its pull request may merge, but has to wait for another ticket to merge first | Blocked | that ticket |
   | 8 | its pull request may merge and hasn't | Finishing up; Stuck after 2 hours, even if an agent is testing or merging it | "Approved N ago", or "Ready to merge" if it needs no approval; "conflict" if there is one |
   | 9 | docket gave it a slot and it hasn't started | On deck | "Starting" |
   | 10 | its last slot ran out before it started | Stuck, until it gets another | "Got a slot but didn't start" |
   | 11 | it is in line for a slot | On deck | its place |
   | 12 | its build ended and review has not started | Finishing up; Stuck after 30 minutes | "Finished, waiting for review" |
   | 13 | review or a later stage has started, including merged but not closed | Finishing up; Stuck after 2 hours with nothing new in its build record, no agent on it and no test pass running | the stage |
   | 14 | the owner has not approved it | Needs your approval | |
   | 15 | it is planning that needs the owner in a chat, and nothing else blocks it | Blocked | "Planning you're doing in chat" |
   | 16 | it waits for another ticket, or would edit the same files as a running build | Blocked | that ticket |
   | 17 | it is claimed and nothing is running | On deck; Stuck after 30 minutes | "Starting", then "Claimed, nothing running" |
   | 18 | anything else | On deck, last, with no place | "Not in line yet" |

4. (user) Stuck is the only meaning of "stalled" in docket: failed builds, usage limits, finished work nobody has picked up for 30 minutes, and approved pull requests not merged after 2 hours. (agent call) Stops at a prompt, checks over 45 minutes, slots that ran out and claims with nothing running are stalls docket already reports, and they stay.
   (agent call, flagged for the owner) Row 13 adds one: review or a later stage where nothing has happened for 2 hours. Without it, a review nobody finishes would look healthy forever.
5. (user) A pull request waiting for the owner is Blocked, under "Waiting for you". Once approved it is Finishing up and says how long ago that was.
   (agent call) An approval ends a hold that only waited for it, even if nobody has cleared that hold. An approval that no longer covers the pull request (new commits, or a conflict that was fixed) puts it back to waiting, and the 2 hours start again from the next approval.
6. (agent call) The 30 minutes start when the build gave its slot back, which docket already records, or when its report was filed if that is earlier. For a claim they start at the claim's build record. The 2 hours start at the recorded approval, or when the pull request opened if it needs none, and for row 13 at the newest line in the build record. All of these are saved records, so every reader gets the same answer. If there is no start time, the row shows no time and does not turn into Stuck by the clock.
7. (agent call) If Herdr can't be read, docket keeps the last answer and its age for rows 4, 6 and 9 to 12. It does not call anything Stuck because a build can't be seen.
8. (agent call) `docket stalled` keeps its command name and its data for tools. What it prints for people, and its count, are the Stuck tickets. Tools that react the moment a build ends still can.

### What is on the page

9. (user) Home replaces the Board as the first tab as soon as it works, with no switch back. List, Graph, Timeline and Backlog stay.
10. (user) Layout B. Top to bottom: Stuck (hidden when empty); then lanes for Building, Finishing up and On deck, with Blocked under On deck; then epics and other work; then Landed. In a large window Blocked is a fourth lane, and epics and Landed sit side by side. In a narrow window everything is one column of rows.
11. (user) Each lane shows at least five tickets, and as many as fit in a taller window, then "Show N more", which opens the rest in place. (agent call) Stuck shows all of its tickets.
12. (user) A card shows the project (in All projects), the ticket number, the time or stage, and the title. The number gives way first when a card is narrow. (agent call) It shows whole or not at all, and stays reachable by hovering and by opening the ticket, and "Copy number" stays.
13. (agent call) Order: Stuck longest first; Building longest first; Finishing up closest to merging first, then longest; On deck as in decision 14.
14. (user) On deck lists only tickets that can start, in docket's own start order, with their place. (agent call) Tickets that already have a slot, or were just claimed, come first and say "Starting"; ones not in line yet come last, with no place. A build that needs another round says "Continues a build". A ticket's place is its place in the machine's line, so one project's page can start at 3.
15. (user) An empty On deck says why, for example "Nothing approved can start. 21 tickets are blocked.", with "7 waiting for your approval" linking to Work approvals. (agent call) That link also shows when On deck has tickets, below them. If the order can't be read yet, the lane says "Working out the order…" and gives no places.

### Blocked

16. (user) One row per cause with the number of tickets it holds up; opening it lists them. Causes come in this order: waiting for you; other work, most held up first; dates and machines. (agent call) A last part, "Other reasons", holds everything else in the hold's own words.
17. (agent call) The cause is the end of the chain: if A waits for B and B waits for C, both A and B count under C. Every blocked ticket counts once. If a ticket waits for several things, the owner comes first, then the cause holding up the most tickets, then the lowest number.
18. (agent call) A cause that is itself a ticket shows its state, so "Stuck" on a cause is visible at once. A cause in another project shows that project. A cause that needs the owner's approval, or sits in Backlog, counts as waiting for you and says so. Tickets that wait for each other in a circle are one row, "Waiting for each other".
19. (agent call) A row under "Waiting for you" opens that question, step or pull request in the Decisions tabs. Planning that needs the owner in a chat (every planning ticket except research) is one row, "Planning you're doing in chat", and opens its map. A cause that is a ticket opens the ticket.
20. (agent call) A date that has passed says "Was due 27 December" and stays in Blocked. Docket does not clear holds because of this page.
21. (agent call) A hold can name a machine it waits for. Until a hold does, its text appears under "Other reasons", never as a guessed machine.

### Epics and other work

22. (user) One line per epic: name, closed out of total, what is building, finishing or stuck, and the one thing holding up most of it. Moving epics first, then held ones, then ones not started. An epic whose open tickets are all in Backlog is left out.
23. (agent call) The count is the one Graph shows today: direct children, Backlog included. An epic inside another epic has its own line, indented under it. An epic with no tickets says "No tickets yet". An epic whose tickets are all closed says "All done", comes before the ones not started, and stays until it is closed.
24. (user) Standalone tickets are listed by name with their state and reason, next to their project's epics: under "Not in an epic" in one project, and after the project's epics in All projects. (agent call) Closed and Backlog ones are left out. Ones that need approval are included, because this is the only place Home names them.
25. (user) In All projects this part is grouped by project. (agent call) Projects come in the owner's order, and the "moving first" order applies inside each one. Parked projects are left out, with "N parked projects not shown" at the end.
26. (user) A menu on an epic's line has Move to Backlog and, for a finished epic, Close epic. Both keep today's confirmation. (user) Home also opens a ticket or epic, and a build's terminal. (agent call) The terminal opens from a button on Building, Finishing up and Stuck cards that have a live one.

### One epic

27. (user) Clicking an epic opens the same lanes with only that epic's tickets, and a way back to Home. (agent call) "Home" or Escape returns to the same scroll position. Graph stays on the same epic, as today, and "Start coordinator" for a large epic keeps working from there. Tickets of an epic inside it are included. Blocked still names causes outside the epic.
28. (user) The epic filters (Active, Cross-blocked, Idle, Finished) leave Home and stay in Graph. "Blocked only" and "Show Done" go; List filters both ways.

### Landed

29. (user) "Today" and "Yesterday", each with a count and the latest five, and the rest one click away. (agent call) These are tickets closed that day in the machine's time, epics left out. Only the day is stored, so within a day they follow the order their records were closed in Git, and no time is shown.

### All projects, other machines and commands

30. (user) All projects mixes every project's tickets in the lanes, labelled by project. A single project shows only its own, with no labels.
31. (user) Decisions stay in their tabs. Home shows counts and links, not the cards.
32. (agent call) Another machine's tab shows Home from that machine's own answer, including its own start order. If its docket is too old to send one, Home says "NAME's docket is older and can't show Home yet" and the other tabs work.
33. (agent call) A new read-only command gives the same page as data, so chats, agents and the phone view read what the owner sees. It never records a slot or tells a coordinator anything. The window's `board` command for agents keeps working and opens Home.
34. (agent call) The footer count says "N stuck" and opens Home at the top.

### Facts to add

35. (user) Time in stage, the fix round, and when a test pass is running. Until each is recorded, Home leaves it out instead of guessing.
    (agent call) The first two are already in build records and only need reading. Dispatch writes a line when it starts a test pass, and docket shows "Tests running" from that line until the result line. A line with no result after 45 minutes falls under row 6 of the table.
36. (agent call) The mockup's "Waiting for tests" was worked out from time in review. The real page says "In review" until the line in decision 35 exists.

### Order

37. (user) Three parts. First the shared state (decisions 1 to 8), with List, Graph, Timeline, the open ticket and the footer using it. Then Home (9 to 34), which removes the Board. Then the added facts (21 and 35). (agent call) Between the first two parts the Board keeps its lanes and places each ticket by the new state: Finishing up under its handoff shelf, On deck under Ready, Stuck under Stalled.

### Rules

What a ticket's state allows and forbids, checked with a model in the design pack:

- A ticket the owner must act on is never shown as Stuck or On deck.
- A pull request the owner has approved is never shown as waiting for that approval.
- A pull request that may merge, and waits for nothing, is Stuck after 2 hours unless an agent is changing its code.
- A failed build with no recorded wait always shows as Stuck.
- On deck never holds a ticket that is blocked or not approved, unless its build has already begun.
- Building always means an agent is working on it.
- An open, approved ticket always has one state.

### What the page says

| State of the page | What shows |
| --- | --- |
| First read | "Reading tickets and builds…" with grey bars in place of rows |
| Nothing building | "Nothing is building. N slots are free." |
| Nothing finishing | "Nothing is being reviewed, tested or merged." |
| Nothing on deck | decision 15 |
| Nothing blocked | "Nothing is blocked." |
| No epics or standalone work | "No open work." |
| Nothing landed | "Nothing landed today or yesterday." |
| No tickets at all | "No tickets yet." |
| Herdr can't be read | "Can't see which builds are running. Herdr isn't answering, so Building and On deck may be wrong. Last read 4 min ago." and Try again |
| GitHub can't be read | "Can't read pull requests. Approvals and merges may be out of date. Last read 4 min ago." and Try again |
| One project can't be read | that project's name, the reason and Try again; the others still show |
| Another machine is out of contact | its last page with its age, and no actions |

## Acceptance checks

1. For every open ticket in every tracked project, Home, List, Graph, Timeline, the open ticket and the new command give the same state. Baseline: the research found eight ways they differ today.
2. Every open, approved ticket that is not in Backlog appears exactly once among Stuck, Building, Finishing up, On deck and Blocked, and Blocked's number equals the sum of its rows.
3. The four pull requests from 2026-12-26 that were approved and unmerged, replayed from saved records: each shows as Stuck with "Approved 5 h ago", none as waiting for the owner. Baseline: two showed as "Review the pull request", one as stopped, one as building.
4. On deck's order matches the order in which docket then gives out slots, on a scratch machine setup where nothing else changes between the two.
5. Approve a pull request: within one refresh it moves from Blocked to Finishing up. Merge it and close its ticket: it moves to Landed. Merged but not closed, it says so under Finishing up.
6. Stop a build with no hold: it shows as Finishing up, then as Stuck after 30 minutes, using a test clock. Put a hold on it: it moves to Blocked with that reason. The same at review: Stuck after 2 hours with nothing recorded, and not while a test pass runs.
7. Stop Herdr: the page says so, keeps the last answer and its age, and nothing new becomes Stuck.
8. A project with nothing approved to start says why On deck is empty, with a link to what needs approval.
9. Opening Home for all projects takes no longer than opening the Board does today, measured on the same machine before the change, with the current slot history.
10. The new command, run repeatedly, changes no slot record and sends no notice.
11. From outside docket: during a normal working day, the owner answers "are we stalled, and on what?" from Home alone, and compares it with what the coordinator says.

## Verification plan

- Test seams: the one function that decides a state, tested with a table of facts against decision 3 (new); the command's output, for a whole page (new); the window's simulated-input tests, for opening, showing more, the epic view and going back (existing); dispatch's build record tests, for the test-pass line (existing).
- A saved snapshot of the five projects from 2026-12-26 (108 open tickets, 21 epics) as a fixture, with names from private projects left out.
- The rules above are checked with a model (design pack, State).
- Pictures of every row in "What the page says", and of a busy day, at large, normal and narrow sizes, light and dark, compared with the picked mockup.
- After part one, and again after part two, check 1 runs against the live projects.

## Ask-first boundaries

- Changing the 30 minute, 2 hour or 45 minute limits.
- Changing the start order, or letting this page clear a hold or restart a build.
- Changing data that dispatch, foreman or the hooks read from existing commands.
- Moving any other tab, or adding a second overview beside Home.
- Changing anything on the work Mac beyond its normal docket update.

## Left to the builder

- Names of the function, the new command and its fields.
- How the state answer is cached and refreshed, within check 9.
- The exact widths at which the layout changes, close to the mockup's.
- The words dispatch writes for the start of a test pass.
- How to split the parts into tickets.

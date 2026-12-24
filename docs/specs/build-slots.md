# Build slots: who gets the next one

Ticket: docket-nwi (wayfinder map). Owner answers: docket-nwi.1 to docket-nwi.8, recorded in their Notes. Replay: docket-nwi.7. Design pack: [build-slots.design.md](build-slots.design.md).

## Goal

Docket decides, for every configured project on one machine, which waiting job gets the next build slot, tells that project's coordinator, and counts every build that runs, so approved work is not blocked and slots never sit empty while work waits.

## Why

The map: "a way to intelligently allocate build-limit slots so as not to block work and maximize efficiency of the overall process". Today slots go first come, first served. On 2026-12-19 one project took all 5 free slots in one sweep, twenty of its tickets sat behind one ticket, ranking ignored unblockers, fix rounds competed with new builds, and design rounds waiting for a slot showed as needs_design. Coordinators filed 19 hand-made holds reading "waiting for a build slot (8 of 8 in use)" while the build logs showed 4 builds working.

The owner, on project priority: "I'd like to be able to prioritize projects so that while one might still be made available to all projects not parked, the rest can be filled from prioritized project."

Success: every unparked project with startable approved work starts promptly; finishing work never waits behind a new start; nothing runs uncounted; and docket's own records can say how long each ticket waited for a slot.

## Non-goals

- **The machine boundary.** Slots, the total, project order and the wait history are per machine. No pooling or lending between this desktop and `work_mac`. `work_mac` runs the same rule on its own settings, with no Jev.
- **Later weighting.** A slot is one build whatever its model cost, CPU-heavy gates or quota use. Weighting by any of these is later work.
- **Review backpressure** (holding new starts while pull requests wait for the owner). Open, owner-approved, parked outside this spec.
- Changing the total's value, or what counts as one build (decision 2).
- Preemption, reserved slots for finishing work, or going over the total on purpose.
- Jev scoring unblock value, or Jev at slot time.
- Per-epic limits. Repo caps stay as they are (decision 12).
- Anti-goals: a build that runs without being counted; a slot left empty while startable work that could use it waits; a grant that two coordinators both act on. Any of these is a failure even if the ranking is right.

## Decisions

1. (owner) Docket ranks every project's waiting work on this machine and grants slots. Each coordinator starts only what docket granted to its project. Coordinators don't negotiate.
2. (owner) A slot is one actively working build. A build counts as running only while its turn is working. A stopped, quota-waiting or reportless-ended build frees its slot.
3. (owner) Slot accounting. Each unparked project has one guaranteed slot outside the build limit, so total = build limit + number of unparked projects. A project's first running build uses its guaranteed slot; its further builds use the shared limit. A parked project gets neither; its running builds finish and still count.
4. (owner) Today's total stays 8 (limit 5 + 3 guaranteed for the three unparked projects).
5. (owner) Lending. An empty guaranteed slot is lent to the next ranked work until its own project has startable work. A borrowed build is never stopped. When the lending project gets work, it gets the next free slot first.
6. (owner) No preemption and no reserved slots. A running build is never stopped to make room.
7. (owner) Finishing work is a job on a ticket whose build already exists: a fix round after a send-back, a resume after a quota, harness or auth stall, a model step-up after stuck rounds, and the real build after a design pick. It takes a normal slot and goes first. A first design round is a new start. A design round takes a slot, ranks as a new start of its ticket, and its wait shows as waiting for a slot, not needs design.
8. (owner) The guarantee. A project counts when it has at least one Go job that could start now (ready, not held, not waiting on the owner, project unparked). With more such projects than free slots, the project that has waited longest since its last build start goes first. A project's guaranteed grant is its best job by the tiers in decision 9.
9. (owner) Ranking tiers, highest first. P0 comes before these tiers in the shared queue and when choosing a project's best job for its guaranteed slot (docket-nwi.28). It does not change which project can reclaim its guaranteed slot first. Use the tiers to order jobs within each priority group.

   | # | Tier | Order |
   | --- | --- | --- |
   | 1 | Finishing | finishing work before new starts and design rounds |
   | 2 | Unblocker | unblock count of 1 or more before 0 |
   | 3 | Unblock count | higher first |
   | 4 | Project order | the owner's list; unlisted projects last |
   | 5 | Priority | 0 first |
   | 6 | Size | Jev bucket small, medium, large; missing means medium |
   | 7 | Time since Go | earlier first, on the Go clock of decision 14 |
   | 8 | Ticket ID | final tie-break |

10. (owner) Unblock value. A ticket counts toward another's value when it is open, has Go, and waits on it through `blocked_by` or a hold whose wait target is that ticket. Parent and child links don't count. Counted transitively to depth 3, across all configured projects, as a plain count.
11. (owner) Docket refuses a hold whose reason is a slot wait, so slot waits can't inflate unblock counts.
12. (owner) Per-project caps stay as an optional ceiling, applied after the guarantee; none by default.
13. (owner) Project order is an ordered list the owner sets in the window, stored in the machine's docket settings, not in any repo. It is tier 4: unblockers stay above it, and it breaks ties within a tier, strictly in list order. Initial order: docket, skills, dotfiles.
14. (owner) Go clock. A ticket's clock starts at its Go. A child that inherits an epic's Go starts at the later of the epic's Go and the child's filing day.
15. (owner) Docket keeps a per-machine, append-only wait history with at least: startable, waiting for a slot, got a slot, freed.
16. (owner) Jev scores two things as Choices: the model a ticket needs (Haiku, Sonnet or Opus) and a described size bucket (small, medium, large). It scores once at Go and again if the body changes before the ticket starts; never at slot time. Each score is stored with its confidence, time and the pinned Jev model ID, and ranking reads only stored scores, so it can be replayed. A coordinator override with a reason always wins. Below confidence 0.55, or with no score, the ticket counts as medium on the default builder. Ranking runs without Jev.
17. (owner) Only docket, skills and dotfiles may send ticket text to Jev, each opting in with one setting. Nothing from `work_mac`. Setting the TypeSafe key is an owner step.
18. (owner) The owner sets the total; the shared limit follows. Today's global build limit (8) keeps its value and becomes "total builds on this machine". Shared limit = total − unparked projects, never below 0. Parking a project moves its guaranteed slot into the shared limit; adding an unparked project takes one from it. If unparked projects outnumber the total, guaranteed grants go by decision 8 until the total is full. The window and `docket capacity` show all three numbers.
19. (agent call) Counting everything. Every job needs a grant and counts while running: new starts, design rounds, fix rounds (including a round sent into a live terminal), resumes, restarts, model step-ups, the real build after a pick, and coordinator `--self` builds. A `--self` build holds its slot from its start until its report or release, because the coordinator's own turn can't be split from it. (owner) A turn seen working without a grant still counts (it may take the total over by one), is logged as ungranted and shows a warning. Map pickups worked live in a coordinator's chat stay uncounted, as today; a map ticket launched as a build counts.
20. (agent call) How jobs join the queue. New starts and design rounds join by themselves when startable. A ticket with an owner-specified look queues as new work even if it still carries the `design` label. Otherwise a missing, incomplete or unapproved design queues a design round. Neither can start while an owner's pick is pending. Finishing jobs join when the coordinator asks for one and names its kind; docket refuses the ask unless a build already exists for the ticket.
21. (agent call) Ranking runs on read. Any docket process that reads slots (the capacity command, the launcher's check, the window's refresh) first ranks and records new grants under one machine-wide lock. The rule is a pure function of the queue, the live build snapshot, settings and the wait history, so any reader produces the same grants. No background service. With the build snapshot unavailable, nothing is granted, as today.
22. (agent call) Notices. A grant reserves its slot. The coordinator learns of it two ways: a notice on the existing coordinator notice route ("Slot granted: docket-abc, fix round. Start it by 14:32."), and its grants listed in `docket capacity` with their expiry. The launcher refuses to start a job without a live grant for that ticket and job. A waiting job shows as waiting for a slot with its place in line and what is ahead of it, in the window and in `docket capacity`; design rounds and finishing jobs included.
23. (agent call) Unused grants. A grant not started within 10 minutes lapses: the slot is ranked again, the job returns to waiting at its usual rank, and the project gets no new grant until its coordinator next reads its grants. A ticket that stops being startable while granted releases its grant at once. For a new build or design round, a live terminal labelled with the ticket confirms its start in any turn state. Scratch terminals and issue chats do not count. A stopped terminal alone cannot use a finishing grant. For a fix round, a higher Herdr `turn` on the same terminal address and creation time proves a working turn ended since the grant was made, even if Docket never saw it working. Without matching turn evidence, finishing jobs still need a working read. A new build first seen idle at turn zero uses its grant and keeps the slot reserved while that exact turn is idle. If the same turn starts working, it continues the logged launch without a warning. If the idle observation ends without that continuation, the reservation ends.
24. (agent call) The wait history is one append-only file of JSON lines per machine in docket's user data folder, never rewritten. Events: startable, waiting, granted (the owner's "got a slot"), started, freed, plus lapsed, left (no longer startable without starting) and seen (a paused project's coordinator read its grants). Each line carries the job kind and the Go time it ranked with, so a replay doesn't depend on Go marks that are deleted at close. Shapes are in the design pack. Fix-round grants and the first `started` line of an idle launch can carry `terminal_turn` (address, creation time, Herdr turn); a `started` line with `continued: true` makes an already logged launch running without adding another Go → start sample. Older lines without the fields still replay.
25. (owner: placement; agent call: the rest) Jev scores live beside the ticket's Go mark in the repo's local docket store, not in the ticket file, and are kept after close. The opt-in and the key live only in the machine's docket settings, so a clone on `work_mac` never sends text. Ranking ignores the model pick; it is exposed for the launcher.
26. (agent call) A hold is a slot wait, and refused with a pointer to waiting for a slot, when its reason speaks of a build slot, the build limit or capacity ("8 of 8 in use").
27. (owner) Reclaiming a lent guaranteed slot (decision 5) goes before finishing work in another project. This replaces docket-nwi.5's "finishing work outranks the guarantee for the last free slot".
28. (agent call) Parking makes a project's jobs not startable: their waits end, any grant is released, and running builds finish.
29. (agent call) Dispatch's go-queue starts exactly the grants `docket capacity` lists for its project. The "remaining > 0" admission for rounds, resumes and design rounds, and the live-terminal exception, go.
30. (agent call) Window. The Go queue shows slot state per row; the Builds menu shows total, guaranteed and shared and sets the total; the project menu gets Move up and Move down for unparked projects. Exact look is a design round with pictures before build.

### A job's slot lifecycle

One row per job (a ticket has at most one job in this machine at a time).

| State | Event | Next | Effect |
| --- | --- | --- | --- |
| not startable | becomes startable (Go, ready, not held, not owner-waiting, unparked) or coordinator asks for a finishing job | waiting | log startable, waiting |
| not startable or waiting | coordinator withdraws a matching finishing ask | stopped | log withdrawal; the job does not rejoin on its own |
| waiting | ranked into a free slot | granted | log granted; notice to the project's coordinator |
| waiting | blocked, held, Go removed or parked | not startable | log left |
| granted | turn seen working | running | log started |
| granted | new build first seen idle at turn zero, with terminal identity | starting | log started; keep the slot reserved |
| starting | the same turn is seen working | running | log started as a continuation, not another launch |
| starting | that idle turn is no longer observed and no turn is working | stopped | log freed; slot ranked again |
| starting | a different turn or terminal is seen working | running | log freed, then started, ungranted; warning |
| granted | other new build or design round first seen stopped, or fix round proved by an advanced turn on the same stopped terminal | stopped | log started, freed; slot ranked again |
| granted | 10 minutes pass unused | waiting | log lapsed; project paused for grants until its coordinator reads them |
| granted | coordinator withdraws a matching finishing ask | stopped | log withdrawal; return the unused grant and rank again, keeping any earlier started claim |
| granted | blocked, held, Go removed or parked | not startable | log left; slot ranked again |
| running | turn ended, blocked, errored, or quota-, harness- or auth-stalled | stopped | log freed; slot ranked again |
| stopped | coordinator asks for a fix round, resume, step-up or the build after a pick | waiting (finishing) | log startable, waiting |
| stopped | reported, in review with nothing asked, or closed | done | none |
| stopped | an older Docket logged the first idle turn as freed, and the same turn is now working | running | log started as a continuation, not another launch |
| not startable, waiting or stopped | turn seen working with no grant | running | log started, ungranted; warning |
| granted | ranked again | refused: one grant per job | |
| starting or running | ranked again, or a slot needed elsewhere | refused: no preemption | |
| launching, starting or running | coordinator withdraws a finishing ask | refused: no preemption | |

Rules:

- Not startable: never ranked, never granted, never counted.
- Waiting: ranked on every read; shown as waiting for a slot with its place in line, never as needs design or held.
- Granted: holds a slot for 10 minutes; only its own project's coordinator may start it.
- Starting: keeps the slot occupied without counting as running or offering another launch grant. It does not lapse while the same turn is idle.
- Running: counts toward the total; is never stopped to make room.
- Stopped: holds no slot. Its next job waits as finishing work.
- Done: holds no slot and makes no demand.
- A parked project's jobs are never granted; its running builds finish and count.

### Ranking, run on every read

| Pass | Who | Order | Stops when |
| --- | --- | --- | --- |
| 1. Guarantee | each unparked, unpaused project with a waiting job and no granted, starting or running build | longest since its last build start first | no free slot |
| 2. Shared | every other waiting job of an unparked, unpaused project, under its cap | P0 first, then the tiers of decision 9 | no free slot |

Free slots = total − granted − starting − running, all projects included. With lending, pass 2 may use every free slot; pass 1 runs first at every read, so a project with new work reclaims the next free slot.

## Acceptance checks

- **Replay, rule only.** Docket's rule, run on the nwi.7 timeline with lending off and a total of 8, reproduces scenario A: Go → start p90 docket 0.91 h, skills 1.20 h, dotfiles 0.80 h, and the same grants except for the pinned P0 and natural-ID differences. Baseline actual, from effective Go: docket 13.2 h, skills 2.9 h, dotfiles 1.4 h.
- **Replay, with lending.** Same timeline with lending on: minutes with a slot free and startable work waiting drop from 305 to 0, and docket's slot-wait p90 is below 4.9 minutes.
- **Counting.** With a fake build snapshot: a `--self` build, a fix round sent into a live terminal and a design round each appear in running and in the wait history. Baseline: none count today (16 `--self` builds and 17 rounds into live terminals went uncounted in nwi.1's week).
- **Stalls free slots.** A quota-stalled terminal and a turn-ended terminal hold no slot; "8 of 8" appears only when 8 turns are working. Baseline: 2026-12-18, 19 tickets held at "8 of 8" while 4 builds worked.
- **One grant, one start.** Two coordinators reading at once with one free slot: exactly one grant is recorded and only that coordinator's launch succeeds; the other's is refused.
- **Guarantee and order.** Docket bursting 10 new starts while skills has one: skills starts within one free slot; the rest of the slots fill in project order; a dotfiles fix round goes before a docket new start.
- **Lapse.** An unused grant lapses after 10 minutes, the slot goes to the next job, and the paused project gets nothing until its coordinator reads its grants.
- **Holds.** A hold reading "waiting for a build slot (8 of 8 in use)" is refused. Baseline: 19 such holds on 2026-12-18.
- **Jev.** With no key or a project not opted in, nothing is sent and every ticket ranks as medium. On a machine without the opt-in, nothing is sent from any project. Each stored score names its pinned model ID; an override with a reason wins over it.
- **Live week (outside the code).** After one week of use, the wait history alone gives each project's slot-wait median and p90 (target: p90 under 10 minutes) and Go → start, reported against the baselines above. The owner sets the project order in the window and sees the Go queue reorder.

## Verification plan

- Core: the rank as a pure function over a queue, a live snapshot and settings, tested from its tier and pass tables (the `docket_fsm::machine!` lifecycle plus a table-driven rank). Port nwi.7's 11 prototype tests first; they are the regression set.
- Replay: a test fixture trimmed from nwi.7's timeline, run through the Rust rank, checked against the numbers above. Kept as a check for later rule changes.
- CLI: `docket capacity --json` with the existing fake Herdr snapshot seam, for grants, place in line, lapses, ungranted starts and parking. Two processes racing under the machine lock.
- Hold refusal and the wait history: core tests on the store.
- Jev: behind one interface with a fake; no network in tests.
- Window: rendered tests for the Go queue rows, the Builds menu and the project order control, after the design round.
- Skills: launcher and go-queue script tests with a fake `docket capacity` (grant required, lapse, `--self`).
- Last: the owner's live week.

## Ask-first boundaries

- Any change to the total's value, the count of one build, or preemption.
- Weighting by model, CPU or quota; anything about review backpressure; anything across machines.
- Sending ticket text anywhere but Jev, or from any project not opted in, or from `work_mac`.
- Any window change beyond decision 30, or any look not picked in the design round.
- Changing a tier's position.

## Left to the builder

- Exact command and flag names for asking for a finishing job and for a Jev override, within decisions 16 and 20.
- The lock and its timeout for decision 21.
- Whether Herdr's working state flickers between tool calls, and if so a short grace before a slot frees (measure first; default none).
- The word list that marks a hold reason as a slot wait (decision 26).
- Notice wording, within decision 22.

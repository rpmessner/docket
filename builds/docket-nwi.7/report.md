# docket-nwi.7: the build-slot rule as a table, replayed over last week

Throwaway prototype, 2026-12-19 (UTC). No docket code, tickets, holds or config changed; no builds run.
Window: 2026-12-12 04:20 to 2026-12-19 04:20 UTC, the same as docket-nwi.1. Projects: docket, skills, dotfiles.

## For the owner

Last week, almost none of the long waits between Go and a build starting were caused by slots, so the
new rule would barely have changed them. The pi build logs show builds are short (median 11 minutes of activity) and
the queue cleared within about half an hour even at the busiest moments. The 13 to 50 hour waits came from things the
rule doesn't touch: an owner instruction to wait (docket-vbl), tickets filed long after the epic Go they inherited
(the `lqi` Mac checks, which also inflated nwi.1's 54 h p90), and gaps with no record at all. Replaying the rule with
8 slots in total (a limit of 5 plus 3 guaranteed) costs docket a little: its p90 slot wait goes from about 0 to
5 minutes, because skills' and dotfiles' guaranteed slots sat empty for 305 minutes over the week while docket work
waited behind them. With a limit of 8 plus 3 guaranteed (11 in total), that idle time drops to 37 minutes and
almost nothing waits. Finishing work went first as intended. The one real slot jam, on 2026-12-18 evening (19 tickets
held "8 of 8 in use"), can't be replayed: the pi logs show only 4 builds active then and none after 22:00, so
whatever filled the slots (stalled agy terminals, silent gates or a stale count) left no history.

## The rule

Code: `rule.py` (`rank(queue, running, config) -> grants`, pure). Tests: `test_rule.py` (11 tests, all pass:
`cd builds/docket-nwi.7 && python3 -m unittest test_rule.py`).

### Slots

| Slot | How many | Who fills it |
| --- | --- | --- |
| Guaranteed | one per unparked project | that project's first running build |
| Spare | the build limit | every further build, and any build of a parked or unlisted project |

Total concurrent builds = limit + number of unparked projects. Nothing is preempted. A parked project gets no slot;
its running builds finish and count against the spare limit.

### Passes, run whenever a slot frees or the queue changes

| Pass | Candidates | Order | Guard |
| --- | --- | --- | --- |
| 1. Guaranteed | each unparked project with no running build and a startable candidate | the project waiting longest since its last build start first | free total slots > 0 (binds only when parked builds overrun the limit) |
| 2. Spare | every other candidate of an unparked project | the tiers below | spare running < limit and total running < limit + unparked |

A project's pass-1 grant is its best candidate by the tiers below.

### Tiers within a pass, highest first

| # | Tier | Key | From |
| --- | --- | --- | --- |
| 1 | Finishing | fix round, resume, model step-up, real build after a design pick | nwi.3 |
| 2 | Unblocker | unblock count ≥ 1 beats 0 | nwi.4 |
| 3 | Unblock count | higher first (open Go tickets waiting through blocked_by or a hold, depth 3, any project) | nwi.4 |
| 4 | Project order | index in the owner's list; unlisted last | nwi.8 |
| 5 | Priority | 0 first | nwi.1 |
| 6 | Jev size | small, medium, large; missing = medium | nwi.6 |
| 7 | Time since Go | earlier first | nwi.5 |
| 8 | Ticket ID | deterministic final tie-break | (added) |

Design rounds rank as new starts of their ticket. Two readings I chose that the decisions don't spell out: the
unblocker, project-order and later tiers also order work inside the finishing tier, and the ticket ID is a final
tie-break.

## How the replay works

Scripts, read-only, re-runnable: `extract.py` (writes `timeline.json`), then `replay.py` (writes `replay.json`; its
printout is in `replay-output.txt`).

Timeline, by nwi.1's sources and method:

- **Go:** `ready.<id>.mark` in each repo's `notices.json`, plus current Go marks. 108 docket, 53 skills and 11 dotfiles
  marks in the window (nwi.1 found 108, 54 and 11).
- **Build start and end:** pi sessions. A job starts at "Read `<repo>/builds/<id>/<brief>.md` and do what it says". The
  session is cut at idle gaps over 30 minutes. A later segment with no new brief is a resume. The job's end is its last
  message before the cut.
- **Kind:** a ticket's first job is a new start, or a design round when its brief's `## Design` line reads "Design
  round". Later jobs: the same brief again → resume; a design-round brief → another design round (new-start rank); the
  first build brief after a design round → real build after the pick; any other new brief → fix round.
- **Ready:** the later of effective Go and the close of the last `blocked_by` ticket (first commit on any branch that
  sets `status: closed`, else the file's mtime on the closed date, else noon on that date). It is never later than the
  actual start: a build that started before its blocker closed was stacked, so it was startable.
- **Effective Go:** the later of the Go mark and 00:00 US Eastern on the ticket's created date. Eight docket and two
  skills tickets inherited an epic Go from days before they were filed; counting from the mark makes them look like
  73 h waits.
- **Later jobs** (fix rounds, resumes, the build after a pick) become eligible at their previous job's replayed end
  plus the real gap between the two, so review and owner time is kept and only slot time moves.
- **Fixed load:** jobs that started before the window, and 51 builds in two other configured projects (both parked now;
  all on 2026-12-13/14), run at their real times and count against the limit. The replay can't move them.

Scenarios, all run through the same timeline:

| Scenario | Rule | Slots | Eligible from |
| --- | --- | --- | --- |
| Actual | what happened (limit 8, first come first served) | 8 | n/a |
| A | new rule | limit 5 + 3 guaranteed = 8 | ready time above |
| B | new rule | limit 8 + 3 guaranteed = 11 | ready time above |
| T | today's rule, approximated: one limit, finishing work first, then priority, then first ready | 8 | ready time above |
| A-late | new rule | 5 + 3 = 8 | each job's actual start (the rule can only add waits) |

T is the control. A − T is what the rule itself changes; actual − A is mostly what the replay can't see (holds,
owner waits, coordinator latency).

## Results

### Go → build start per project, hours (median / p90)

Measured set: Go in the window and a pi build after the Go mark (docket 70, skills 31, dotfiles 7).

| Project | Actual, from the Go mark (nwi.1 method) | Actual, from effective Go | A (5 + 3) | B (8 + 3) | T (today, 8) | A-late |
| --- | --- | --- | --- | --- | --- | --- |
| docket | 0.26 / 56.6 | 0.26 / 13.2 | 0.00 / 0.91 | 0.00 / 0.91 | 0.00 / 0.91 | 0.44 / 13.2 |
| skills | 0.02 / 2.9 | 0.02 / 2.9 | 0.00 / 1.20 | 0.00 / 1.20 | 0.00 / 1.20 | 0.02 / 2.9 |
| dotfiles | 0.01 / 1.4 | 0.01 / 1.4 | 0.00 / 0.80 | 0.00 / 0.80 | 0.00 / 0.80 | 0.01 / 1.4 |

The replayed p90s near 1 h are blocker waits, not slot waits. They are equal in A, B and T because slots never
bound for long.

### Slot wait alone (replayed start − ready), minutes: median / p90 / max, all jobs including rounds

| Project | A (5 + 3) | B (8 + 3) | T (today, 8) |
| --- | --- | --- | --- |
| docket (442 jobs) | 0 / 4.9 / 28.7 (92 waited) | 0 / 0 / 17.6 (19) | 0 / 0 / 20.2 (43) |
| skills (159) | 0 / 1.4 / 13.8 (22) | 0 / 0 / 9.5 (2) | 0 / 0 / 13.1 (13) |
| dotfiles (81) | 0 / 10.5 / 19.5 (26) | 0 / 0 / 4.9 (8) | 0 / 6.5 / 15.9 (25) |

| Kind | A | B | T |
| --- | --- | --- | --- |
| Finishing (152 jobs) | 0 / 1.4 / 18.1 (25 waited) | 0 / 0 / 5.2 (5) | 0 / 0 / 18.1 (10) |
| New start and design round (530) | 0 / 5.3 / 28.7 (115) | 0 / 0 / 17.6 (24) | 0 / 1.1 / 20.2 (71) |

Finishing work still waits sometimes in A because nothing is preempted: when every slot holds a running build, a fix
round waits for the next one to end. The rule never granted more than 8 in A; the replay's peak of 10 on 2026-12-14
01:52 is the two fixed builds from the other projects.

Grants in A over the week: 196 in guaranteed slots, 486 in spare slots. By reason: 152 finishing, 25 unblockers,
60 design rounds, 445 other new starts.

### Top 10 differences, actual vs A

| Ticket | Project | Actual | A | Why |
| --- | --- | --- | --- | --- |
| docket-vbl | docket | 50.1 h | 0.2 h | Owner instruction: start only after the far views had been used for real; then design questions. Not a slot wait; no hold record survives. |
| docket-lqi.31 | docket | 16.6 h | 0.2 h | Mac check filed 2026-12-17 under the epic's 2026-12-14 Go. Its file was first committed 22 min after the build started, so the real wait was probably minutes. The created date only bounds it. |
| docket-lqi.32 | docket | 16.6 h | 0.2 h | Same as lqi.31. |
| docket-sh3.7 | docket | 15.5 h | 0.0 h | Filed 2026-12-18 under an inherited Go. Unknown cause; no blocker, no surviving hold. |
| docket-v2q.6 | docket | 14.0 h | 0.0 h | Go 00:36 US Eastern, started 14:36. Unknown cause; no blocker or hold on record. Overnight, so likely coordinator or owner latency. |
| docket-lqi.30 | docket | 13.1 h | 0.2 h | Same as lqi.31. |
| docket-lqi.29 | docket | 12.5 h | 0.1 h | Same as lqi.31. |
| docket-lqi.28 | docket | 12.3 h | 0.0 h | Same as lqi.31. |
| docket-lqi.27 | docket | 11.8 h | 0.0 h | Same as lqi.31. |
| docket-lqi.25 | docket | 11.2 h | 0.0 h | Same as lqi.31. |

None of the ten is a slot wait the rule would fix. They show what docket lacks a record of.

### What the rule itself changes (T vs A, same timeline)

| Ticket | T | A | Why |
| --- | --- | --- | --- |
| docket-xg4.7, .8, .6, .9 | 10–15 min | 20–25 min | The xg4 burst at 2026-12-17 22:00: docket can hold only 6 of the 8 slots (its guaranteed one plus 5 spare) while skills and dotfiles have nothing to start. |
| docket-xg4.4, .3 | 1 min | 10 min | Same burst. |
| docket-lqi.30, docket-2ht.1 | 0 | 10 min | Same effect at other times. |
| sk-4wr.11 | 10 min | 0 | Skills' guaranteed slot lets it start beside a docket burst. |
| sk-stz | 0 | 9 min | Spare slots go to docket first (project order). |

With B (11 slots) every difference against T is a few minutes in the new rule's favour, apart from docket-2ht.6's
3.7 h, which is a blocker wait in both.

### Moments the rule would leave a slot idle

| Scenario | Stretches with work waiting and a slot free | Total | Longest |
| --- | --- | --- | --- |
| A (5 + 3) | 161 | 305 min | about 9 min each, e.g. 2026-12-17 20:00–20:09 (dotfiles' slot empty), 2026-12-17 18:36–18:45 and 2026-12-15 03:42–03:51 (skills' and dotfiles' slots empty), docket waiting |
| B (8 + 3) | 25 | 37 min | 7 min, 2026-12-15 20:36–20:43 |

Every idle stretch is the same shape: skills and/or dotfiles had nothing startable, so their guaranteed slots sat
empty while docket tickets (once a skills ticket) waited for a spare slot. That is the rule working as decided. With
8 in total, slots sat idle with work waiting for about 5 hours over the week; with 11 in total, about 37 minutes.

### The jam the replay can't see

On 2026-12-18 at 20:37 the docket coordinator held 19 tickets as "waiting for a build slot (8 of 8 in use)". At
that time the pi logs show 4 active builds (2 docket, 2 skills), one at 22:00 and none from 01:00 to the window end.
The last agy log ends at 19:27 UTC that day, after a quota stall. At the window end, 7 Go tickets in docket were still
held for a slot (docket-e8q 30.5 h, a05 9.2 h, yz6 9.2 h, xsb 9.1 h, 5de 8.8 h, el0 7.0 h, u0h 6.8 h). They have no
start, so they are not in the medians above. Under the replayed occupancy they would have started at once. Docket keeps
no history of `running`, so I can't tell whether the slots were really full (agy terminals still marked working
through the quota stall, long silent gates) or the count was stale.

## Assumptions and data gaps

A gap is unknown, not zero. Each one below means the replay's waits are a lower bound.

- **No slot-wait history.** Docket records no ready, waiting-for-slot or granted time and no `running` history, so
  "ready" is rebuilt from Go and blocker closes. Holds, owner waits, design questions and coordinator latency are
  invisible, and the replay treats them as zero.
- **Hold history.** Hold files are deleted on release. Only the 26 live holds are known, and the replay uses none of
  them: the slot holds are what the rule replaces, and the other holds have no start time.
- **Created times.** Tickets are filed uncommitted and committed later in batches (docket's main checkout has 260
  uncommitted ticket files), so the add commit is often after the build started. Effective Go uses 00:00 US Eastern on
  the created date, the earliest the ticket could have existed. Waits for tickets filed after an inherited Go
  (8 docket, 2 skills) lie somewhere between minutes and the value shown.
- **Close times.** 693 from commits, 55 from file mtime, 37 noon on the closed date, 59 unknown (open or no date).
- **agy builds.** The 17 skills agy builds with unknown start times, and any agy build's slot time, are missing from
  both actual and replay. Slot pressure is understated.
- **`--self` builds** (16 in nwi.1) have no pi session and are not in either side. Today docket doesn't count them
  either.
- **Build length.** A job lasts from its brief to its last message before 30 idle minutes. A silent gate longer than
  that splits the job into a resume, releasing the slot in between. That undercounts occupancy. Rounds sent into a
  live terminal count as separate jobs only when they arrive as a new brief message.
- **Parking history.** Not recorded. The replay assumes docket, skills and dotfiles were unparked all week and the
  other configured projects parked, as now. The two other projects' 51 builds (2026-12-13/14) suggest they were
  unparked then; if so, the limit for those nights would have been 3, not 5.
- **Project order** for spare slots: docket, skills, dotfiles (assumed; the owner hasn't set one).
- **Jev size:** no scores last week, so every ticket is medium. The size tier never decided anything.
- **blocked_by** is each ticket's current version, not its history. The unblock count uses blocked_by only (no
  holds). A waiter counts while it is open, has Go and hasn't started.
- **Today's rule (T)** is an approximation: one global queue, finishing work first, then priority, then first ready.
  Real cross-project order was whichever coordinator woke first.
- **Measured set.** A ticket counts once, at its first pi build after the Go mark (as in nwi.1): docket 70, skills 31,
  dotfiles 7. nwi.1 matched 73, 32 and 7; the small gap is session matching.

## Questions this raises

1. With 8 slots in total, the guaranteed slots for skills and dotfiles sat empty about 5 hours over the week while
   docket waited. Is that the price you want for the guarantee, or should an empty guaranteed slot lend itself to the
   next project until its owner has work (a loan that ends when its current build ends, so still no preemption)?
2. Should the limit be 8 + guarantees (11 in total, scenario B)? Last week's builds were short enough that 11 would
   have cleared almost every queue at once. CPU and quota weren't measured here.
3. The 2026-12-18 jam: should docket stop counting a build as running when its agent has gone silent past a threshold
   or hit a quota stall? That night, "8 of 8" was not what the pi logs show.
4. Should docket start recording wait history now (became ready, waited for a slot, granted, `running` over time, and
   Go and hold records kept after close)? Without it, a second replay can only bound waits, not measure them.
5. An epic's inherited Go predates children filed later. Should a child's Go-to-start clock start when the child is
   filed, not at the epic's Go? That alone takes docket's p90 from 57 h to 13 h in this measure (nwi.1 had 54 h).
6. Should the unblocker, project-order and priority tiers also order work inside the finishing tier, as this prototype
   does?
7. What is the owner-ordered project list? The replay assumed docket, skills, dotfiles.

## Files

- `rule.py`: the rule as tables (`SLOTS`, `PASSES`, `TIERS`) plus `rank()` and `unblock_counts()`.
- `test_rule.py`: 11 unit tests.
- `extract.py`: builds `timeline.json` from notices, pi sessions, tickets, git and holds.
- `replay.py`: runs scenarios A, B, T and A-late; writes `replay.json`.
- `replay-output.txt`: the printout behind the tables above.

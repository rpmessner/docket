# What the home page can show from facts docket already has

Read 2026-12-26, 16:35 to 16:39 EST (21:35 to 21:39 UTC), at main `b5ff0302`. Read-only.

## In short

**The page can be built mostly from facts docket already has, for one project or all of them.**

What it can show today:

- **Building.** Every live build, its title, its stage and its terminal.
- **On deck, in the real start order.** Docket already keeps one line for the whole machine. Approved tickets that could start join it by themselves.
- **Blocked, with a reason on every row.** Every approved ticket that isn't moving has a recorded reason.
- **Epics and standalone tickets.** Progress counts, what is building, and every standalone ticket by name.

What it can't show yet:

- **Whether you have already approved a pull request.** Four skills pull requests were approved at 11:40 this morning and are still open. Docket's ticket views show two as "Review the pull request", one as stopped and one as building.
- **When something landed.** Tickets store a closing day, not a time, and docket doesn't record merge times. "Landed today" works; "landed in the last 24 hours" does not.
- **How long a build has been in its stage, and its model.** Both are written down, but the window can't read them yet.
- **That a change is being re-tested.** Nothing records the start of a test run.
- **What mainly holds up an epic.** Docket knows the reason for each ticket, but has no one-line answer for the epic.

What that means for the page:

- **On deck will usually be short.** Only 2 tickets were in line across all five projects, both from form-engine. Docket, skills, foreman and dotfiles had none.
- **Blocked will be long.** 58 of 108 open tickets waited on another ticket, and 19 more were on hold. Grouping matters more here than anywhere else.
- **Ten builds had stopped and needed someone to pick them up.** They are neither building, on deck nor blocked. The page needs a place for them.
- **Docket's views already disagree about some tickets.** If the page picks one existing view's rule, it will inherit that. It needs one shared answer.

## Findings

Paths are under `~/dev/utils/docket/crates/` unless they start with `/`. "Inferred" marks anything I concluded rather than read or ran.

### Each fact: source, reach, freshness, failure

| Fact | Source | All projects? | Refreshed by | When unreadable |
|---|---|---|---|---|
| Tickets, epics, approvals, holds, questions, steps | ticket files and `<git common dir>/docket/`; `docket-window/src/model.rs:507-549` | Yes, except parked projects (`model.rs:337-342`) | File watchers | Project is marked unreadable with a reason (`model.rs:83-117`). An unreadable hold shows as blocked, "state unknown" (`docket-window/src/dashboard.rs:154-181`). Unreadable steps count as none, with a notice |
| Live builds | Herdr; `docket-core/src/herdr.rs:411-462` | Yes | 3 s poll (`docket-window/src/lib.rs:647-650`) | No builds listed; views fall back to claims (`lib.rs:609-646`, `docket-window/src/graph.rs:145-151`) |
| Start order | `docket-core/src/slots/reading.rs:97-133` | Yes, one line for the machine | Same 3 s poll | No order: "loading" or "paused" (`docket-window/src/go/slots.rs:98-196`) |
| Build stage | `~/dev/utils/docket/builds/<id>/loop.md` in each project | Yes | Its own file watcher (`model.rs:222-285, 551-580`) | Silently no stage |
| Pull requests | GitHub listing | Yes | 60 s when in use, 300 s idle, up to 480 s after errors (`docket-window/src/pulls/refresh.rs:72-74, 238-335`) | Keeps the old rows and shows the error |
| Closed date | `closed` on the ticket | Yes | File watcher | As for tickets |

### 1. Can on deck use the real start order?

**Yes, for every approved ticket that could start now.**

- The machine's line is `Reading.waiting`: every waiting job, in order, with its place and what is ahead of it (`docket-core/src/slots/reading.rs:97-116`, built at `:2525-2626`). It is not cut off after the next few.
- **Approved tickets do not have to ask.** Each read adds every approved, startable, unclaimed ticket of every unparked project (`docket-cli/src/slots.rs:702-751, 795-814`). Only jobs that continue an earlier build must be asked for by the coordinator (`~/dev/utils/docket/docs/specs/build-slots.md`, decision 20).
- **The ranker accepts supplied candidates.** `rank()` is public, pure and takes any list of jobs (`docket-core/src/slots/rank.rs:59-189`, `docket-core/src/slots.rs:18`). It returns only enough grants to fill the free slots, so the page should read the line instead.
- Order is decided by finishing work, then what unblocks others, project order, priority, size and time since approval (`rank.rs:11-20`). A project's guaranteed slot is served first.

**Not in the line:**

- Approved tickets blocked by a ticket, a hold or the owner. They have no place.
- Tickets waiting because they would edit the same files as a running build. These sit in a separate list (`reading.rs:141-155`).
- Tickets granted a slot but not yet started. These are in `granted` (`reading.rs:114`).
- Unapproved tickets. A forecast exists, but it places each one alone, not together (`docket-core/src/slots/reading/forecast.rs:12-68`).

**Cautions:**

- The order is a snapshot. New approvals or finishing work can reorder it.
- The window waits for a first pull request listing from every readable project before showing an order (`go/slots.rs:107-110`).
- The page should use the window's read, not `docket capacity`. That command can record grants, notify coordinators and count as the coordinator reading its grants (`docket-cli/src/slots.rs:500-519`, `reading.rs:58-61`).
- `docket capacity --json` lists only the current project's line (`docket-cli/src/capacity.rs:174-190`).

### 2. Which fact identifies each state?

"Accounting" means `docket stalled` and its core rules (`docket-core/src/stalled.rs:82-146`). It covers approved, non-epic tickets. In all five projects, no open ticket was left without an answer.

| State | Identified by | Can it be told apart? |
|---|---|---|
| Building | Live working terminal | Yes, but includes coordinator work after the build (see below) |
| Ended turn | Terminal open, not working: `turn_ended` | Yes |
| In review, publishing | Last stage in `loop.md`: `review`, `publish` | Yes, if the stage line is current |
| Being re-tested | Only finished checks are logged, as pass or fail | **No** |
| Pull request waiting for the owner | Open pull request, or a hold naming one | **Not from approved, in ticket views** |
| Pull request approved, unmerged | `docket pull show <url> --json`, or the Pull requests screen (`docket-window/src/pulls/decision.rs:29-75`, `pulls/refresh.rs:193-197`) | **Only there.** Ticket views treat every open pull request as waiting on the owner (`docket-window/src/go/pickup.rs:114-116`) |
| Waiting for a slot | The line; accounting gives `waiting_for_slot` and a place | Yes |
| Held until a date | Hold target `until:<time>` (`docket-core/src/pickup.rs:46-102`) | Only when the hold uses it |
| Held for a machine | Free text only | **No** |
| Held for another reason | Hold target: ticket, pull request, instruction, owner, question, condition, parked project | Yes from the hold; accounting drops the target and keeps the text |
| Blocked by a ticket here | `blocked_by`; accounting names the first open blocker only (`stalled.rs:451-542`) | Yes |
| Blocked by a ticket elsewhere | `foreign_blockers`, with that ticket's title, status and project (`docket-core/src/repository/blockers.rs`) | Yes |
| Stopped or failed build | `build_error`, `agent_dead`, `usage_limit`, `build_blocked`, `gate_stalled` (over 45 min) | Yes |
| Unapproved | No recorded decision (`docket-core/src/repository.rs:542-558`) | Yes |
| Backlog | Status `deferred` | Yes |

Real cases from today:

- **Approved but unmerged.** `docket pull show` reported all four as `owner_approved`, between 16:40:30 and 16:40:45 UTC. GitHub still listed all four as open. Ticket views showed:

  | Ticket | Pull request | Shown as |
  |---|---|---|
  | sk-04s.4 | skills #396 | held, "Review the pull request" |
  | sk-xr6.112 | skills #397 | held, "Review the pull request" |
  | sk-4v2.2 | skills #398, has merge conflicts | turn ended |
  | sk-xr6.108 | skills #386 | building |

- **"Building" that isn't a build.** sk-xr6.108 was at stage `integrate`, and its terminal belonged to the coordinator. fm-0v5.36 and fm-0v5.37 also shared one coordinator terminal. That is 3 of the 16 "building" tickets.
- **Dates and machines hidden in other holds.** docket-nwi.22 and docket-p9m.19.4 wait for a date but are filed as a harness condition with a reset time. docket-e8q waits for a Mac but is filed as a date.

### 3. What is known about a running build?

| Fact | Recorded? | Can the window use it now? |
|---|---|---|
| Title, terminal | Yes | Yes |
| Stage | Yes, last stage line | Yes. The Factory view already lists live builds by stage across projects (`docket-window/src/graph/factory.rs:43-100`) |
| Time in stage | Yes, every stage line has a time | **No.** The time is parsed but private (`docket-core/src/doc/loop_record.rs:32-43, 235-244, 385-392`) |
| Model | Yes, `Model:` line | **No.** Parsed but private (`loop_record.rs:71`) |
| Harness | Yes, `Harness:` line | **No.** Not parsed into a field (`loop_record.rs:447-506`) |
| Fix round | Yes | **No.** Parsed but private |
| What it is doing right now | No | No |

- The launcher or coordinator writes the stage line, so it can lag. Two docket tickets were at `review` with their build stopped.
- Coordinator-built work may have no model line. fm-0v5.36 had none.
- Not every build has a stage log: 240 of docket's 497 build records do, and 212 of skills' 378. Older records account for the gap (inferred).

### 4. How is landed work dated?

**By closing day only.** Closing writes today's date in the machine's own time zone (`docket-core/src/status.rs:20-27`, `docket-core/src/repository/write/triage.rs:538`). Docket stores no merge time.

- The Pull requests screen remembers merged links only to match a coordinator, with no time (`docket-window/src/pulls.rs:192`).
- Close reasons often say "Merged in PR #615", but the wording varies.
- The `integrate` stage time is not a merge time. sk-xr6.108 entered `integrate` at 16:40:44 UTC and its pull request was still open five hours later.
- Merge times do exist, in local git history and on GitHub. The two gave the same counts.

### 5. Where do views disagree about the same ticket?

1. **Slot waits.** The Board uses an older per-project rule based on priority (`docket-core/src/capacity.rs:74-96`, `docket-window/src/board.rs:273-283`). Work approvals uses the real line (`docket-window/src/go/pickup.rs:245-291`). One can say "ready" while the other says "third in line".
2. **Stopped builds.** There are three rules for "stalled": the List and Board (`docket-window/src/display_state.rs:112-217`), the ticket drawer and Timeline (`docket-window/src/graph.rs:131-143`), and accounting. For docket-ivk and docket-vbd, `docket stalled` said the turn had ended. From the code, the List would say "waiting for review" and the drawer "stalled" (inferred; I did not drive the window).
3. **Granted but not started.** `docket capacity` had granted docket-n0r.14 a slot, while `docket stalled` seconds later said nothing was working on it. It was building within two minutes.
4. **Approved pull requests.** See the four in question 2.
5. **Epic progress.** The headline count includes sub-epics and Backlog (`docket-core/src/repository.rs:516, 718-731`). The Board tile's lane counts leave both out (`docket-window/src/dashboard.rs:238-248`).
6. **"Unblocks N".** The Board counts direct dependants in one project (`docket-window/src/graph.rs:294-303`). The ranker counts three levels deep, across projects, approved only (`docket-core/src/slots/inputs.rs:8-86`).
7. **Ready order.** The Board sorts by unblocks, then priority (`docket-window/src/dashboard.rs:268-271`). That is not the start order.
8. **Linking a pull request to a ticket.** One rule uses branch, title or changed files; another uses branch only (`docket-window/src/pulls.rs:301-332`).

### Epics and standalone tickets

- **Progress and what's moving:** available, as counts (`docket-window/src/graph/summary.rs:33-96`).
- **What holds it:** only blockers outside the epic are summarised. There is no single main reason.
- **Standalone tickets:** all are available by name. A ticket also counts as standalone when its epic is in Backlog (`docket-window/src/board/standalone.rs:62-69`). Today's tile shows at most three.

### 6. Real amounts

Read 16:37 EST from `docket ls`, `docket ready --go` and `docket stalled` (all `--json`) in each project. Epics are left out of the ticket rows.

| | docket | skills | form-engine | foreman | dotfiles | All |
|---|---|---|---|---|---|---|
| Open tickets | 25 | 35 | 29 | 10 | 9 | **108** |
| Building | 7 | 7 | 0 | 2 | 0 | **16** |
| Turn ended | 2 | 8 | 0 | 0 | 0 | **10** |
| In line for a slot | 0 | 0 | 2 | 0 | 0 | **2** |
| Blocked by a ticket | 11 | 13 | 18 | 7 | 9 | **58** |
| On hold | 4 | 5 | 9 | 1 | 0 | **19** |
| Worked on inside its epic's planning map | 1 | 2 | 0 | 0 | 0 | **3** |
| Standalone (also counted above) | 6 | 1 | 0 | 0 | 1 | **8** |
| Open epics | 6 | 5 | 7 | 2 | 1 | **21** |
| Backlog tickets | 7 | 0 | 1 | 0 | 0 | **8** |

- **Slots:** 14 of 15 in use at 21:35 UTC, then the last was granted to docket-n0r.14.
- **On deck:** fe-8f6.16, then fe-tme.8. Both continue builds that had already begun. No new ticket was waiting to start.
- **What the 19 holds wait for:** another ticket 12 (two name their own epic), a date 2, a harness condition 2 (really dates), a pull request 2 (both approved), an owner instruction 1.

**Open epics, closed of total direct children:**

| Project | Epics |
|---|---|
| docket | aub 0/5, n0r 5/14, nwi 62/63, p9m 24/26, p9m.19 16/18 (inside p9m), q9m 0/6 |
| skills | 0kq 9/16, 04s 4/14, 4v2 3/4, ax0 0/12, xr6 113/117 |
| form-engine | 8f6 3/20, 033 0/0, 813 9/12, djr 12/13, irb 3/4, lwp 24/26, tme 7/13 |
| foreman | 0v5 32/37, lvf 0/5 |
| dotfiles | uef 1/9 |

Edge cases for mockups: fe-033 has no children, docket-aub has only Backlog children, and fe-djr's one remaining child is in Backlog.

**Landed work:**

| | docket | skills | form-engine | foreman | dotfiles | All |
|---|---|---|---|---|---|---|
| Pull requests merged, last 24 h | 12 | 19 | 3 | 4 | 2 | **40** |
| Pull requests merged, last 48 h | 23 | 35 | 13 | 6 | 5 | **82** |
| Tickets closed 26 Dec (to 16:37) | 3 | 10 | 2 | 2 | 2 | **19** |
| Tickets closed 25 Dec | 22 | 22 | 3 | 3 | 2 | **52** |
| Tickets closed 24 Dec | 27 | 27 | 23 | 0 | 4 | **81** |

Tickets closed in exactly 24 or 48 hours can't be counted, because only the day is stored. The closed rows include epics. The merge counts include pull requests that belong to no ticket.

**Title lengths, in characters:**

| | docket | skills | form-engine | foreman | dotfiles |
|---|---|---|---|---|---|
| Open tickets: typical (median) | 65 | 57 | 40 | 52 | 60 |
| Open tickets: 9 in 10 are under about | 93 | 75 | 71 | 81 | 79 |
| Open tickets: longest | 99 | 85 | 80 | 81 | 79 |
| Epics: longest | 70 | 70 | 70 | 53 | 70 |
| Any ticket ever: longest | 142 | 164 | 110 | 94 | 115 |

Longest open title: "pull show refuses a merge when review applies at the pull request but the build skipped it as risky".

## Gaps

| Missing fact | Smallest thing that would supply it | Repo |
|---|---|---|
| Pull request approved but unmerged, on the ticket | Pass the existing pull request decision to the ticket state | docket |
| One state per ticket, shared by all views | One function that the page and the other views call; replace the Board's old slot rule with the real line | docket |
| Merge time | Read it from the local merge commit, or record it at close-out | docket to read; skills if recorded at close-out |
| Time in stage | Expose the time already parsed with the last stage line | docket |
| Model, harness, fix round | Expose the private fields; parse `Harness:` | docket |
| Being re-tested | Write a "check started" line to the build record, then read it | skills to write, docket to read |
| Coordinator work shown as building | Use the stage as well as the terminal: `integrate` is not building | docket |
| Held for a machine | A `machine:` hold target | docket, then skills to use it |
| Date waits filed as something else | Re-file those holds with `until:<time>` | No code; coordinators |
| Hold type in accounting | Keep the hold target beside its text | docket |
| Granted, not yet started | Add it as an accounted state | docket |
| Same-files waits as a blocked reason | Show the existing separate list | docket |
| What mainly holds an epic | A rule that sums up its tickets' reasons | docket |

### Recommendations

These are suggestions, not findings.

1. **On deck should be granted tickets, then the line, and nothing else.** Blocked tickets have no honest place in the order.
2. **Design the empty on-deck state first.** Four of five projects would have shown it today.
3. **Add a "needs picking up" group** for ended turns and failed builds. "Something broken" fits failures, but not a build that finished and is waiting.
4. **Move approved, unmerged pull requests out of "waiting for the owner".** Otherwise the page asks for approvals already given.
5. **Group blocked rows by the root cause.** Several form-engine tickets trace back to the same drums build, fe-8f6.16.
6. **Label recent work by day** ("today", "yesterday") until merge times exist.
7. **Settle the shared ticket state before building the page.** Most of the disagreements above come from not having one.

## What I could not check, and refused commands

- **The window itself.** I did not open or drive it. What its views show is read from code.
- **Pull request data inside the slot read.** The slot history recorded no pull request data for any project at 21:37 UTC. I don't know why.
- **Read cost.** The slot history file is 682 MB. I did not measure whether that slows the page's reads.
- **Counts are a snapshot.** Builds started and stopped while I was reading, so sources a minute apart can differ by one.
- **Two commands were refused by a guard hook.**
  - A loop of `docket show` calls that also asked for docket's version ("Owner action or unclear target"). I dropped it, read those five related tickets as files, and never read the version.
  - A shell command that wrote a counting script to my scratch folder. The hook said to use the file tool, so I did.
- **One possible side effect.** I ran `docket capacity --json` once in docket. As noted in question 1, that command can record grants.
- I ran no tests or builds.

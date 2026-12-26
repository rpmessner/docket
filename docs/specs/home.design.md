# Design pack: Home

[Spec](home.md) · docket-aub · Drawn at docket `b5ff0302`

**Legend:** + green = added, ~ amber = changed, − red = removed. Unmarked parts exist today.

## Data

No database. These are files and live readings. Home stores nothing of its own.

```mermaid
erDiagram
  TICKET ||--o| TICKET_STATE : "+ worked out, not stored"
  HOLD |o--|| TICKET : "waits"
  BUILD_RECORD |o--|| TICKET : "stages"
  TERMINAL |o--o| TICKET : "live build"
  PULL_REQUEST |o--o| TICKET : "asks"
  APPROVAL |o--|| PULL_REQUEST : "owner"
  SLOT_LINE |o--o| TICKET : "place"
  EPIC_LINE ||--o{ TICKET_STATE : "+ adds up"
  CAUSE ||--o{ TICKET_STATE : "+ holds up"
  TICKET_STATE {
    string state "+ building, finishing, deck, blocked, stuck, done, approval"
    string reason "+"
    string cause "+ ticket, owner ask, date, machine or text"
    string since "+ empty when not known"
    int place "+ on deck only"
  }
  HOLD {
    string target "~ + machine"
    string text
  }
  BUILD_RECORD {
    string stage
    string stage_at "~ parsed today, now readable"
    int round "~ parsed today, now readable"
    string test_started "+ written by dispatch"
  }
  APPROVAL {
    string head
    string at
  }
  CAUSE {
    string kind "+ you, other work, date or machine, other"
    int holds_up "+ each blocked ticket once"
  }
  EPIC_LINE {
    int closed "direct children, as Graph counts"
    int total
    string mostly_held_by "+"
  }
```

From: `crates/docket-core/src/graph.rs` (`State`), `stalled.rs` (`Accounted`), `doc/loop_record.rs` (`StageEntry`, `LoopRecord`), `slots/reading.rs` (`Reading.waiting`), `pull/receipt/store.rs` (approval time), and the accepted research on docket-aub.1.

| Record | Change | Who writes | Can be undone | Moving over |
| --- | --- | --- | --- | --- |
| Ticket state | + worked out on each read | nobody | n/a | none |
| Hold target | + `machine` | coordinators, through docket | yes | old holds keep their text, shown under "Other reasons" |
| Test started | + a line in the build record | dispatch | n/a | older records have none, so nothing is shown |
| When the build ended | none: read from the slot history, or the report | docket, as today | n/a | none |
| Board lanes, Slot wait and handoff shelf | − with part two | | | none |

## State

### Now: three answers for one ticket

The Board and List use this order. The open ticket and Timeline use a second rule, and `docket stalled` a third.

```mermaid
flowchart TD
  A["Ticket"] --> B{"Closed?"}
  B -- yes --> DONE["Done"]
  B -- no --> C{"Hold or question unreadable?"}
  C -- yes --> BL["Blocked"]
  C -- no --> D{"Check stuck over 45 min?"}
  D -- yes --> ST["Stalled"]
  D -- no --> E{"Recorded wait?"}
  E -- yes --> OLD["Blocked, or its older state"]
  E -- no --> F{"Working?"}
  F -- yes --> BU["Building, at any stage"]
  F -- no --> G{"Failed or usage limit?"}
  G -- yes --> ST
  G -- no --> H{"In review or publishing?"}
  H -- yes --> HO["Coordinator handoff"]
  H -- no --> I{"Ended or claimed, nothing running?"}
  I -- yes --> ST
  I -- no --> J["Ready or Blocked"]
```

From: `project()` in `crates/docket-window/src/display_state.rs`. An approved pull request counts as a recorded wait here (`crates/docket-window/src/go/pickup.rs`), which is why approved work still says "Review the pull request".

### Proposed: + one answer

```mermaid
stateDiagram-v2
  classDef added fill:#d4f7d4,stroke:#2a8a2a,color:#111
  s0: Needs your approval
  s1: On deck
  s2: Blocked, other work or a hold
  s3: Building
  s4: Finishing up
  s5: Stuck
  s6: Blocked, waiting for your Approve
  s7: Done
  [*] --> s0
  s0 --> s1: you approve the ticket
  s0 --> s2: you approve the ticket
  s1 --> s2: it has to wait
  s2 --> s1: the wait ends
  s1 --> s3: it gets a slot and starts
  s3 --> s4: the build finishes
  s3 --> s5: the build fails
  s4 --> s1: it needs another round
  s4 --> s2: it has to wait
  s4 --> s5: nothing happens for too long or the build fails
  s5 --> s1: it needs another round
  s5 --> s2: it has to wait
  s4 --> s6: its pull request opens or the approval no longer covers it
  s2 --> s4: the wait ends
  s2 --> s5: the wait ends or the build fails
  s5 --> s4: review starts or it needs another round or the build finishes
  s6 --> s4: you Approve
  s6 --> s2: it has to wait or you Approve
  s5 --> s6: its pull request opens or the approval no longer covers it
  s4 --> s7: it merges
  s2 --> s6: the wait ends or the approval no longer covers it
  s6 --> s5: you Approve
  s4 --> s3: it gets a slot and starts
  s5 --> s7: it merges
  s5 --> s3: it gets a slot and starts
  s2 --> s3: it gets a slot and starts
  s6 --> s3: it gets a slot and starts
  s3 --> s2: the build finishes
  s3 --> s6: the build finishes or the build fails
  class s0,s1,s2,s3,s4,s5,s6,s7 added
```

Checked with TLC: 119 states, 405 steps, no rule broken. "Too long" is 30 minutes before review and 2 hours after.

| Rule checked | Result |
| --- | --- |
| A pull request waiting for you is Blocked, never Stuck or On deck, unless an agent is changing its code | holds |
| A pull request you approved is never shown as waiting for that approval | holds |
| A failed build with no recorded wait is always Stuck | holds |
| An approved pull request that waits for nothing is Stuck after 2 hours, unless an agent is changing its code | holds |
| On deck never holds a ticket that is blocked or not approved, unless its build has begun | holds |
| Building always means an agent is working | holds |
| An open, approved ticket always has one state | holds |

The fourth rule came from replaying 26 December. In the first draft, a coordinator working on an approved pull request hid a five-hour wait. The order in decision 3 now prevents that. A cold read of the spec then added three more cases: a review nobody finishes, a merge that must wait for another ticket, and a pull request that needs no approval.

Not modelled: unreadable records, checks stuck over 45 minutes, slots given and lost, planning, bare claims, same-file waits and several blockers at once. The builder's table of cases covers those.

Model: `~/.cache/owner-chat/home-model/`. To run it again: `~/.agents/skills/statechart/scripts/statechart Ticket.tla --config Ticket.cfg --view ticket.view.ts --out <new folder>`.

## Flows

### Opening Home

```mermaid
sequenceDiagram
  actor You
  participant H as Home
  participant S as One state per ticket
  participant R as Records
  participant L as Herdr and GitHub
  You->>H: open a project, or All projects
  H-->>You: Reading tickets and builds
  H->>S: every ticket in view
  S->>R: tickets, holds, approvals, build records
  S->>L: live builds, start order, pull requests
  alt both answer
    S-->>H: state, reason, cause and times
    H-->>You: Stuck, lanes, Blocked, epics, Landed
  else Herdr doesn't answer
    S-->>H: the last answer and its age
    H-->>You: Can't see which builds are running, Try again
    Note over H: nothing becomes Stuck because of this
  end
```

### An approved pull request, to landed or stuck

```mermaid
sequenceDiagram
  actor You
  participant H as Home
  participant P as Pull requests tab
  participant C as Coordinator
  Note over H: Blocked, waiting for you
  You->>H: click the row
  H->>P: open that pull request
  You->>P: Approve
  Note over H: you Approve, so Finishing up, "Approved just now"
  alt merged within 2 hours
    C->>C: test again if needed, then merge
    Note over H: it merges, so Landed today
  else a conflict was fixed and the approval no longer covers it
    Note over H: Blocked, waiting for you again
  else 2 hours pass
    Note over H: Stuck, "Approved 2 h ago"
  end
```

### A build, from on deck to review

```mermaid
sequenceDiagram
  participant D as Docket slots
  participant C as Coordinator
  participant B as Build
  participant H as Home
  D->>H: place 1 in the line (On deck)
  D->>C: slot given (On deck, "Starting")
  C->>B: start (Building)
  alt the build fails or hits a limit
    B-->>H: Stuck, and why
    C->>D: ask for another round (On deck, "Continues a build")
  else it finishes
    B-->>C: report (Finishing up, "Finished, waiting for review")
    C->>C: start review within 30 minutes, or it shows as Stuck
    C->>H: test pass starts and ends (Finishing up, "Tests running")
  end
```

## UI

Mockup: `~/.cache/owner-chat/home-mockups/index.html?variant=B`, layout B, picked in docket-q-60d972c9905a2085. It uses docket's live theme and this afternoon's tickets. After the pick it was changed to match later answers: ticket numbers on cards, and epics grouped by project. The other two layouts stay in the file for comparison.

Where things go:

| Board today | Home |
| --- | --- |
| Epic map with counts per state | − replaced by the lanes, with one line per epic below |
| Blocked lane | ~ one row per cause |
| Ready and Slot wait lanes | ~ On deck, in start order |
| Building lane | ~ Building, only while code is written |
| Coordinator handoff shelf | ~ Finishing up |
| Stalled lane and "N stalled" in the footer | ~ Stuck, at the top, and "N stuck" |
| Up to three standalone tickets | ~ every one, by name |
| Active, Cross-blocked, Idle, Finished | − from here; Graph keeps them |
| Blocked only, Show Done | − List has both |
| Focused epic | ~ the same lanes for one epic |
| | + Landed |

States and their words are in the spec, under "What the page says". The mockup draws: a busy day, work on deck, nothing running, loading, and Herdr not answering; all projects, docket and dotfiles; large, normal and narrow; dark and light. It does not draw GitHub not answering, one project that can't be read, another machine, or the view of one epic. Those reuse what is drawn, and the build's pictures must include them.

Fixed after a critique of the first drawings: Blocked was below the fold, so it moved under On deck; narrow windows use rows, not cards; approved but unmerged work is red. Left open: "Waiting for tests" in the mockup is an estimate, and the real page says "In review" until dispatch records test passes (decision 36).

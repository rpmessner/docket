# Design pack: Triage

Spec: [triage.md](triage.md) · Drawn at: docket `9fc4a0af` · Legend: + green = added, ~ amber = changed, − red = removed. Unmarked parts exist today.

## Data

No database. These are files and live readings.

```mermaid
erDiagram
  FIRST_LIST ||--o{ TICKET : "+ puts first"
  PAUSE |o--|| TICKET : "+ stops new builds"
  GO_MARK |o--|| TICKET : "approval"
  HOLD |o--|| TICKET : "coordinator wait"
  JOB }o--|| TICKET : "asks for a slot"
  FIRST_LIST {
    int place "+ order, all projects"
    string ticket "+ epic or ticket"
  }
  PAUSE {
    string ticket "+ epic or ticket"
    string until "+ ticket or epic, or empty"
    string at "+ when the owner paused it"
  }
  GO_MARK {
    string by
    string at
  }
  HOLD {
    string reason
    string waits_on
  }
  JOB {
    string project
    string kind "finishing or new"
    int unblocks
    int priority
    int first_place "+ from the list, empty if not on it"
  }
  TICKET {
    string id
    string parent
    string blocked_by
    string created "shown as age"
  }
```

From: `Hold` in `crates/docket-core/src/pickup.rs`, `GoMark` in `ticket.rs`, `Job` in `slots.rs`.

| Record | Change | Where | Who writes | Can be undone | Moving over |
| --- | --- | --- | --- | --- | --- |
| First list | + one list for the machine | machine settings, beside the project order | owner only | yes | starts empty |
| Pause | + one file per paused epic or ticket | the shared Git folder, beside approvals and holds | owner only | yes | the code moves paused on 2026-12-26, after the owner confirms |
| Slot job | + place on the First list | worked out on each read | nobody | n/a | none |
| Approval, hold | none | | | | |

## State

### Now: approved, held or in Backlog

```mermaid
stateDiagram-v2
  classDef gap fill:#f9e2af,color:#111
  Asking: Needs your approval
  Blocked: Approved, blocked
  Ready: Approved, ready
  Held: Held by a coordinator
  Backlog: In Backlog, approval gone
  Building: Building
  [*] --> Asking
  Asking --> Blocked: owner approves, a blocker is open
  Asking --> Ready: owner approves
  Blocked --> Ready: last blocker closes
  Ready --> Held: coordinator holds it
  Held --> Ready: hold is released
  Ready --> Building: gets a slot
  Asking --> Backlog: owner moves it to Backlog
  Blocked --> Backlog: owner moves it to Backlog
  Ready --> Backlog: owner moves it to Backlog
  Backlog --> Ready: owner approves again
  class Blocked gap
```

From: `crates/docket-core/src/repository/store/holds.rs` line 363 ("hold requires a ready approved ticket"), `repository/write/triage.rs` (`Triage::Park`, `Triage::BringBack`) and `pickup/kind.rs` (`TABLE`). Amber marks the gap: blocked work can only be paused by giving up its approval.

### Proposed: what First and Pause do to one ticket

Every state and step below is new except In Backlog, building, merging and approval.

```mermaid
stateDiagram-v2
  classDef added fill:#a6e3a1,color:#111
  classDef changed fill:#f9e2af,color:#111
  s0: In turn, waiting
  s1: In Backlog
  s2: First, waiting
  s3: Paused
  s4: In turn, building
  s5: First, building
  s6: Paused, its build finishes
  s7: Done
  [*] --> s0
  s0 --> s1: you move it to Backlog
  s0 --> s2: you choose Do first
  s0 --> s3: you pause it
  s1 --> s0: you bring it back
  s0 --> s4: its build starts
  s2 --> s0: you choose Not first
  s2 --> s1: you move it to Backlog
  s2 --> s3: you pause it
  s3 --> s0: you resume it, or its until is met
  s3 --> s1: you move it to Backlog
  s3 --> s2: you choose Do first
  s4 --> s5: you choose Do first
  s4 --> s6: you pause it
  s2 --> s5: its build starts
  s4 --> s7: it merges
  s5 --> s4: you choose Not first
  s5 --> s6: you pause it
  s6 --> s4: you resume it, or its until is met
  s6 --> s5: you choose Do first
  s5 --> s7: it merges
  s6 --> s7: it merges
  class s2 added
  class s3 added
  class s5 added
  class s6 added
  class s1 changed
```

- **Who fires each step:** Do first, Not first, Pause, Resume, Move to Backlog and Bring back are the owner's. Starting and merging are docket's and the coordinator's, as today. "Its until is met" fires when docket reads that the chosen ticket or epic is closed.
- **In Backlog is amber** because moving there now also ends a pause and a place on the First list.
- **Rules checked:** the eight in the spec, plus "no dead ends". All hold, over 16 states and 63 steps.
- **Left out of the model:** epics covering their tickets, several tickets waiting for each other, project limits, work that isn't approved yet, and a first ticket inside a paused epic. Spec checks 1 to 5 cover the order, limits and warnings.
- **Rerun:** `~/.claude/skills/statechart/scripts/statechart Triage.tla --config Triage.cfg --view triage.view.ts --out out2` in `~/.cache/owner-chat/triage-model`.
- **Formal check: recommended** for the start order: the First list never takes a project's guaranteed slot, and a paused ticket is never given one. Docket's slot order already has this kind of check (`verify-slots`).

### Start order

| Place | Now | Proposed |
| --- | --- | --- |
| Before all | each project's one guaranteed slot | no change; inside it, the First list decides |
| 1 | P0 | ~ work whose build has begun |
| 2 | work whose build has begun | + the First list, and what it waits for |
| 3 | work that unblocks others, most first | ~ P0 |
| 4 | project order | work that unblocks others, most first |
| 5 | priority P1 to P4 | project order |
| 6 | size, time since approval, number | priority P1 to P4, then size, time since approval, number |

From: `TIERS`, `deciding` and `rank_admitted` in `crates/docket-core/src/slots/rank.rs`. Begun work moves ahead of a new P0 build, which is a change from today.

## Flows

### Put something first

```mermaid
sequenceDiagram
  actor You
  participant T as Triage
  participant D as docket
  participant S as Slot order
  participant C as Coordinator
  You->>T: Do first on an epic
  T->>D: add to the First list (Ticket: you choose Do first)
  D-->>T: what it waits for, and why
  T-->>You: its place, what holds it up, Undo
  Note over S: a slot frees up
  S->>D: read the First list and its blockers
  S->>C: slot for the first ready ticket in that chain
  C->>D: build starts (Ticket: its build starts)
  alt nothing in the chain can start
    S->>C: slot for the next in today's order
    T-->>You: the reason, with the button that deals with it
  end
```

### Pause work that something first needs

```mermaid
sequenceDiagram
  actor You
  participant T as Triage
  participant D as docket
  participant C as Coordinator
  You->>T: Pause an epic
  T->>D: what would stop, and what waits for it
  D-->>T: 2 won't start, 8 finish, holds up number 2
  T-->>You: the warning, and Until
  You->>T: Pause
  T->>D: save the pause (Ticket: you pause it)
  alt it can't be saved
    D-->>T: refused
    T-->>You: "Couldn't save that. Nothing changed."
  else saved
    D->>D: take back a slot that hasn't started
    D-->>C: paused, by whom, until when
    Note over C: running builds carry on, nothing new starts
    T-->>You: number 2 now says "You paused this", with Resume
  end
  opt its until is met
    D->>D: end the pause (Ticket: its until is met)
    D-->>C: ready again, approval unchanged
  end
```

## UI

The mockups use docket's colours, type and parts, and the real open tickets from the evening of 2026-12-26. The First list and pauses in them are examples. Do first, Pause, Resume, the arrows and Undo work in the page and change no ticket. Open `~/.cache/owner-chat/triage-mockups/index.html`; the bar at the bottom switches layout, projects, state, window size and theme.

| Layout | Structure | Best at | Weak at |
| --- | --- | --- | --- |
| A: First list | One page: First, with what holds up each choice under it; then Paused; then everything else. Any row opens to show what it waits for and holds up. | Answers "what's blocking what I want first" without a click | The list below is long; dependencies show one item at a time |
| **B: Three columns** (picked by the owner, docket-q-db5bb66eb61e8e7a) | First, In turn, Paused side by side. The selected card's dependencies sit underneath. | Seeing and moving the whole split at once | What holds up a first choice needed a click on each. Fixed after the pick: a First card shows its top two reasons |
| **C: Map** | A map of one choice's chain, with its actions underneath | Seeing how far a pause reaches | One chain at a time; epics that wait for each other get arrows both ways; no list of everything |

### What changes in the window

| Now | Proposed |
| --- | --- |
| Timeline tab | − removed; + Triage in its place |
| Still wanted | − from the window |
| Move to Backlog, Close as stale on a Timeline row | ~ in the menu of the selected card |
| A ticket's own page | + Do first as the button once it is approved, and Pause behind "⋯" ([controls.md](controls.md), decision 15) |

### States

| State | Picture | Copy |
| --- | --- | --- |
| Everyday | B, "Your list today"; large and narrow windows; dark and light | |
| First time | B, "First time" | "Nothing is first, so docket picks the order. Drag work here, or select it and choose Do first." |
| Pausing | B, Pause on "Builds follow docket project settings" | "2 tickets won't start. 8 already running will finish. Your approval stays." |
| Loading | "Loading" | "Reading tickets and builds…" |
| A project can't be read | "A project can't be read" | in the spec |
| No work | "No work" | "No open work. New tickets show here once they're filed." |
| Can't save | not drawn | "Couldn't save that. Nothing changed." |

### Critique

Fixed while drawing:

- B hid what blocks a first choice behind a click. The top two reasons now show on the card.
- B had no way to reorder without dragging. The strip now has arrows.
- The first caption said the list starts "before anything else". That is untrue, because each project keeps a slot.

Left open:

- Hold reasons are coordinators' own words, cut short here, and some read badly ("Road is picked and planned"). Home's ticket for real causes (`docket-boo.3`) replaces most of them.
- Reasons on a First card are cut short at normal width. The full title shows in the strip's tooltip and on the ticket.
- The number beside a reason (tickets it holds up) has no label on the card. The build should give it a tooltip, "holds up 6 tickets".
- The Pause question makes the strip taller, which shortens the columns while it is open.
- The mockup's Questions pane is narrower than the real one, so the columns have less room than drawn.
- The menu is drawn but doesn't work in the mockup. Dragging and opening an epic to its tickets are described, not built.

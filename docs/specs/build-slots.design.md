# Design pack: build slots

[Spec](build-slots.md) · docket-nwi · Drawn at docket `cb517707` (work branch `feat/docket-dnc.37.3-split-desk`); main checkout at `8b9a5d5c` is older and lacks some of the code cited.

**Legend:** + green = added, ~ amber = changed, − = removed. Unmarked parts exist today. Paths start at `crates/` unless qualified. "Skills" means the dispatch skill's scripts and docs.

## Data

No database. Docket keeps records as files; three are new and two settings change.

```mermaid
erDiagram
  MACHINE_SETTINGS ||--o{ PROJECT : "repos, parked"
  MACHINE_SETTINGS {
    int builds_global "~ now means total builds on this machine (8)"
    int builds_shared "+ derived: total minus unparked, never stored"
    list builds_order "+ ordered project roots"
    list jev_projects "+ roots opted in to Jev"
    string jev_model "+ pinned Jev model ID"
  }
  PROJECT {
    path root
    bool parked
    int repo_limit "optional cap, unchanged"
  }
  PROJECT ||--o{ TICKET : has
  TICKET ||--o| GO_MARK : "own or inherited"
  TICKET ||--o| JEV_SCORE : "+ at Go"
  TICKET ||--o{ WAIT_LINE : "+ per job event"
  GO_MARK {
    string by
    string at "deleted at close"
  }
  JEV_SCORE {
    string at "+"
    string jev_model "+ pinned ID"
    string body_hash "+ rescore if changed before start"
    string model_pick "+ haiku, sonnet, opus"
    float model_confidence "+"
    string size_pick "+ small, medium, large"
    float size_confidence "+"
    string override "+ value, reason, by, at"
  }
  WAIT_LINE {
    string at "+"
    string event "+ startable, waiting, granted, started, freed, lapsed, left, seen"
    string project "+ repo prefix"
    string ticket "+"
    string job "+ new, design_round, fix_round, resume, step_up, after_pick, self"
    string slot "+ guaranteed, shared, lent"
    int place "+ place in line when waiting"
    string why "+ tier that decided"
    string go_at "+ Go clock used"
    bool ungranted "+ started with no grant"
  }
```

| Record | Where | Written by | Notes |
| --- | --- | --- | --- |
| + Wait history | one JSON-lines file per machine in docket's user data folder (`docket_platform::data_dir`) | any docket process that ranks, under one machine lock | Append-only, never rewritten. Source of truth for live grants, lapses and pauses: a job's last line says its state. No backfill: history starts at install. |
| + Jev score | beside the Go mark in the repo's local docket store (`<git common dir>/docket/`) | the Go path (CLI and window), or a coordinator override | Kept after close so ranking can be replayed. Not in the ticket file (keeps tickets readable by other tools). |
| ~ `[builds] global` | the machine's docket settings | Builds menu, `docket capacity set --owner` | Value unchanged (8); meaning changes from "limit" to "total" (spec decision 18). |
| + `[builds] order` | same | project menu | Roots, top first. Unlisted roots rank last, in `repos` order. |
| + `[jev]` | same | owner, by hand or a later control | Opt-in roots and the pinned model. The key itself stays in the owner's secrets folder, never in settings. |

One wait-history line, as proposed:

```json
{"at":"2026-12-19T14:22:05Z","event":"granted","project":"docket","ticket":"docket-abc","job":"fix_round","slot":"guaranteed","place":1,"why":"finishing","go_at":"2026-12-19T09:00:00Z"}
```

From: `docket-core/src/capacity.rs` (`Limits`, `Capacity`), `docket-core/src/coordinator.rs` (`Config.repos`, `Config.parked`), `docket-core/src/ticket.rs` (`GoMark`), `docket-platform/src/lib.rs` (`window_config`, `data_dir`). Docket records no wait history, slot grant, Jev score or project order today (nwi.1).

## State

### Now: how a Go ticket's pickup is decided

There is no slot machine today. A pickup is a rule list, then a per-repo slot pass.

```mermaid
flowchart TD
  T["Go ticket, ready"] --> B{"turn working, or claim fallback"}
  B -- yes --> Building["building"]
  B -- no --> H{"hold"}
  H -- "coordinator hold" --> Held["held"]
  H -- "owner hold" --> WOY["waiting on you"]
  H -- none --> D{"design wait"}
  D -- "missing, incomplete, pending, not approved" --> ND["needs design"]
  D -- none --> A{"open ask"}
  A -- yes --> WOY
  A -- no --> P{"open pull"}
  P -- yes --> IR["in review"]
  P -- no --> TU{"turn seen"}
  TU -- "ended, blocked, error" --> ST["turn ended, build blocked, build error"]
  TU -- none --> U["unclaimed"]
  U --> S{"among first 'remaining' unclaimed of this repo"}
  S -- yes --> NX["in next: any coordinator may start it"]
  S -- no --> WS["waiting for a slot"]
```

From: `docket-core/src/pickup.rs::dispatch` and `Pickup::at` (undo and map pickups omitted), `docket-core/src/capacity.rs::Capacity::slot_waits`, `docket-window/src/go/pickup.rs::slot_waits` at `cb517707`. `remaining = min(global − running, repo cap − repo running)`; `running` counts Herdr terminals with a `ticket=` label across all projects, but `next` is worked out per repo, so every project's `next` can list the same free slot. Design rounds, fix rounds and resumes never enter `next` (they start on `remaining > 0` in the launcher), rounds into live terminals skip the check, and `--self` builds are not in `running`.

### Proposed: + a job's slot lifecycle

```mermaid
---
title: "One ticket's build slot (ticket a, project d)"
---
stateDiagram-v2
  state "Legend" as legend {
    lg0: out
    lg1: wait
    lg2: run
  }
  class lg0 tan
  class lg1 orange
  class lg2 teal
  s0: Not startable
  s1: Waiting for a slot
  s2: Granted
  s3: Running
  s4: Stopped, slot freed
  s5: Done
  s6: Waiting for a slot (finishing)
  s7: Granted (finishing)
  s8: Not startable (build exists)
  [*] --> s0
  s0 --> s1: becomes startable
  s1 --> s2: docket grants a slot
  s2 --> s0: blocked, held, Go removed or parked
  s2 --> s1: grant unused for 10 min
  s2 --> s3: turn seen working
  s1 --> s0: blocked, held, Go removed or parked
  s3 --> s4: turn ended, blocked, errored or quota
  s4 --> s5: reported or closed
  s4 --> s6: coordinator asks for a round or resume
  s6 --> s7: docket grants a slot
  s7 --> s6: grant unused for 10 min
  s7 --> s8: blocked, held, Go removed or parked
  s7 --> s3: turn seen working
  s6 --> s8: blocked, held, Go removed or parked
  s8 --> s6: becomes startable
  class s0 tan
  class s1 orange
  class s2 orange
  class s3 teal
  class s4 tan
  class s5 tan
  class s6 orange
  class s7 orange
  class s8 tan
```

Every state and arrow is new (+). From: the spec's lifecycle table, checked with `statechart`. Events: "becomes startable" fires on any read that finds the ticket ready with Go; "coordinator asks" is the new finishing-job ask; "docket grants" is the rank on read; "turn seen working" and "turn ended…" come from the Herdr snapshot (`herdr::Turn`, plus `stalled::Accounted::UsageLimit` for quota); "grant unused" is the 10-minute lapse. The ungranted start (spec table, last live row) is not in the model; it is a warning path, counted like any running build.

Rules checked (all hold): grants never take the machine over its total; no slot sits free while an eligible job waits; a project with waiting work and no slot is served before any shared grant; a paused project gets no grant; a running build leaves only by stopping (no preemption); a new start is never granted while finishing work waits, outside the guarantee pass; no deadlock.

Model: projects d (first in order) and s; full check with tickets a, b in d and c in s, total 2 (2,160 states, all rules hold); chart from a, c and total 1 (176 states, 9 drawn, 297 self-steps of other tickets hidden). Lending is implicit: the model has no reservation for idle projects, and the guarantee rule shows the reclaim. Files: the drafting session's scratch folder (not in the repo; copy them into the spec ticket's build folder to keep them). Rerun: `statechart Slots.tla --config Slots.cfg --view view.mjs --out out2`, and the same for `chart/Chart.tla`.

Formal check: recommended. Property: the number of granted and running jobs never exceeds the total, under concurrent readers taking the machine lock.

### Now and proposed: the Builds menu

```mermaid
stateDiagram-v2
  [*] --> Closed
  Closed --> Open: Toggle
  Open --> Closed: Toggle
  Open --> Open: Change, saves
```

From: `docket-window/src/builds.rs` `machine!` at `cb517707` (refusal `Closed + Change => Hidden` omitted). Unchanged (~ content only): Change now saves the total; the panel adds read-only guaranteed and shared rows. The project order control reuses the project menu's open and close; Move up and Move down save at once, like Park.

## Flows

### A new start: Go to running to freed

```mermaid
sequenceDiagram
  actor Owner
  participant W as Window
  participant R as Rank (core, on read)
  participant L as Wait history
  participant C as Coordinator
  participant X as Launcher (skills)
  participant H as Herdr
  Owner->>W: Go on docket-abc
  W->>R: refresh reads slots
  R->>H: snapshot of working turns
  R->>L: read lines, take machine lock
  R->>L: + startable, waiting (place 1)
  R->>L: + granted (shared, why: priority)
  W->>C: + notice "Slot granted: docket-abc. Start it by 14:32."
  C->>X: start docket-abc
  X->>R: ~ capacity: is there a live grant for docket-abc, new?
  R-->>X: yes
  X->>H: terminal ticket=docket-abc
  H-->>R: turn working (next read)
  R->>L: + started
  H-->>R: turn ended, report written
  R->>L: + freed
  R->>L: + granted to the next job
```

Lifecycle events: becomes startable, docket grants, turn seen working, turn ended. Failure path: the launcher finds no live grant (lapsed, or granted to another job) and refuses; the coordinator reads `docket capacity` again.

### Lending and reclaim

```mermaid
sequenceDiagram
  participant R as Rank
  participant L as Wait history
  participant D as docket coordinator
  participant S as skills coordinator
  Note over R: total 8, docket 1 + 5 shared running, skills and dotfiles idle
  R->>L: + granted docket-x (lent, skills' slot)
  R->>L: + granted docket-y (lent, dotfiles' slot)
  Note over R: skills gets a Go ticket, all 8 slots busy
  R->>L: + waiting sk-1 (place 1, guaranteed pass)
  Note over R: docket-x stays running, never stopped
  R->>L: + freed docket-z
  R->>L: + granted sk-1 (guaranteed, ahead of a docket fix round)
  R->>S: notice "Slot granted: sk-1"
```

Spec decisions 5 and 27. Failure path that matters: none of the lent builds is ever stopped; skills waits for the next free slot.

### A stall frees the slot; the resume ranks as finishing

```mermaid
sequenceDiagram
  participant H as Herdr
  participant R as Rank
  participant L as Wait history
  participant C as Coordinator
  H-->>R: docket-abc turn ended at quota (UsageLimit)
  R->>L: + freed docket-abc
  R->>L: + granted docket-def (next job)
  C->>R: + ask: resume docket-abc
  R->>R: build exists? yes
  R->>L: + startable, waiting (job resume, finishing tier)
  R->>L: + granted docket-abc at the next free slot
```

Failure path: an ask for a finishing job on a ticket with no build is refused ("No build exists for docket-abc; it starts as new work when granted").

### An unused grant lapses

```mermaid
sequenceDiagram
  participant R as Rank
  participant L as Wait history
  participant C as Coordinator (asleep)
  R->>L: + granted docket-abc (expires 14:32)
  Note over C: no start by 14:32
  R->>L: + lapsed docket-abc, project docket paused
  R->>L: + granted sk-2 (next job)
  C->>R: docket capacity
  R->>L: + seen docket
  R->>L: + granted docket-abc at the next free slot
```

### Two coordinators, one free slot

```mermaid
sequenceDiagram
  participant A as docket coordinator
  participant B as skills coordinator
  participant R as Rank
  participant L as Wait history
  A->>R: capacity
  B->>R: capacity
  R->>L: A's read takes the machine lock, grants docket-abc
  R-->>A: granted: docket-abc
  R->>L: B's read waits for the lock, finds no free slot
  R-->>B: waiting: sk-3, place 1
  B->>R: launcher asks to start sk-3
  R-->>B: refused: no live grant
```

Every lifecycle event in the spec appears above: becomes startable, coordinator asks, docket grants, turn seen working, turn stopped, grant unused, blocked or parked (released grant; same path as lapse without the pause), reported or closed (after "freed" in the first flow). The wait history is written in every flow; the Jev score is read by the rank as a tier input and written only at Go (not drawn: one write, no branching).

## UI

Pictures come in a design round before build, for each visible change below. No mockups in this pack.

### Go queue rows (Approved work, pickup text)

Changed: the pickup word and reason on each approved row (`go/pickup.rs::approved`, wire `Pickup.pickup` and `reason`).

| State | Pickup | Reason |
| --- | --- | --- |
| Waiting, new start | ~ "waiting for a slot" | + "3rd in line · behind docket-x (fix round) and sk-1 (skills' guaranteed slot)" |
| Waiting, design round | ~ "waiting for a slot" (was "Needs design approval") | + "Design round · 2nd in line" |
| Waiting, finishing | + "waiting for a slot" (was "turn ended" or "in review") | + "Fix round · next in line" |
| Granted | + "slot granted" | + "Start by 14:32" |
| Lapsed | ~ "waiting for a slot" | + "Slot passed on: the coordinator didn't start it by 14:32" |
| Running without a grant | "building" | + warning "Started without a slot grant" |
| Parked project | unchanged "Project parked" | |
| Loading (no Herdr reading yet) | unchanged | unchanged "Approved work waits for Herdr" |
| Error (history not saved) | ~ "waiting for a slot" | + "Slots paused: history not saved (reason). Try again." |
| Empty | unchanged "Nothing is waiting for your approval." | |

Pictures come in a design round before build.

### Builds menu (footer indicator and panel)

Changed: `builds.rs` label, title and panel rows.

- Indicator, success: ~ "6 running · 1 granted · 3 waiting". Full: "8 running · 3 waiting: all slots busy". Lent: + "· 2 lent" when shared work uses empty guaranteed slots.
- Title: ~ "Builds: 8" (was "Build limit: 8"); unset stays "Set build limit".
- Panel rows: ~ "Total: 8" with −, + and Clear (was "Global"); + "Guaranteed: 3 (docket, skills, dotfiles)" read-only; + "Shared: 5" read-only; "Repo (prefix)" cap row unchanged; footnote unchanged "0 pauses builds".
- Loading: unchanged "Running: unknown · Approved work waits for Herdr".
- Error: unchanged "Build limit not saved: reason. Try again."
- More unparked projects than the total: + "Shared: 0 · 4 projects share 3 slots" in the muted color.
- Far machine (another machine selected): the same rows for that machine's own numbers.

Pictures come in a design round before build.

### Project order (project menu)

Changed: `view/picker.rs::project_menu` rows for unparked projects. Parked group unchanged.

- Success: + each unparked row starts with its place ("1", "2", "3") and gains "Move up" and "Move down" beside Park and Pin; the first row's Move up and the last row's Move down are disabled. A move saves at once and the Go queue reorders.
- Empty: one unparked project, no move buttons.
- Error: + "Project order not saved: reason. Try again." under the row.
- Unlisted projects (new in settings, never ordered) show after the ordered ones with no number until moved.

Pictures come in a design round before build.

### Not visible

`docket capacity` text and JSON (~ `next` becomes this project's live grants; + `total`, `guaranteed`, `shared`, `granted`, `waiting` with place and reason) and the hold refusal ("This hold is a slot wait. Docket shows slot waits itself: leave the ticket as waiting for a slot.") change CLI output, not a page.

ux-critique: not run; there are no mockups yet. It runs on the design round's pictures.

# Design pack: collision checks before a build slot

[Spec](collision.md) · Drawn at docket `dc42cf17` and skills `82c2f470`.

Legend: `+` or teal means added; `~` or amber means changed. Unmarked parts already exist. The proposed views reflect the owner's answers in `docket-q-08be76df02848ce2`. The spec itself still awaits approval.

## Data

No database migration. The proposal adds optional records to the machine's existing append-only wait history. Build and PR path snapshots are derived from their sources, not a second store of ticket or PR state.

```mermaid
erDiagram
  TICKET ||--o{ WAIT_LINE : "admission and job events"
  WAIT_LINE ||--o| ADMISSION_DETAIL : "+ optional admission or launch fields"
  ADMISSION_DETAIL }o--o{ FOOTPRINT_VIEW : "+ pins checked inputs"
  TICKET {
    string id
    string body "~ accepts literal paths within Touches"
  }
  WAIT_LINE {
    timestamp at
    string project
    string ticket
    string job
    string event "~ admission and launch events"
    timestamp go_at
  }
  ADMISSION_DETAIL {
    string target "+ repository and branch"
    string verdict "+ clear or collision or unavailable"
    list blockers "+ identity and exact path or missing input"
    list input_versions "+ checked head and target and scope versions"
    string launch_id "+ set on redemption"
  }
  FOOTPRINT_VIEW {
    string owner "+ ticket or pull URL"
    string target "+ repository and branch"
    string evidence "+ declaration or worktree or PR head"
    list paths "+ exact Git paths"
    bool complete "+ read covered the whole footprint"
  }
```

| Record | Where now | Proposed change | Migration |
| --- | --- | --- | --- |
| Ticket body | Git | Optional path declaration. The existing body field and ticket shape stay. | None. Missing entries mean unknown, not empty. |
| Wait line | Machine-local append-only history | Admission observations and single-use launch redemption. The live grant and its pinned intent are one recorded decision. | None. Old lines still read. Disable enforcement to roll back, but do not discard an unresolved launch or rewrite history. |
| Footprint view | No shared view now | Rebuild from the ticket declaration, local branch and worktree, PR snapshot, and the last live claim. | None. The last confirmed claim is not cleared by losing a cache. |

From `docket-core::slots::history::{WaitLine, Event, History}`, `slots::reading::{Live, Seen}`, `docket-core::ticket::Ticket`, and `docket-cli::slots::Machine::read_with` at `dc42cf17`. The machine lock covers history read, Herdr observation, rank, and append. No collision details are read today.

## State

### Now: slot lifecycle

```mermaid
stateDiagram-v2
  [*] --> NotStartable
  NotStartable --> Waiting: ready or finishing asked
  Stopped --> Waiting: finishing asked
  Waiting --> Granted: ranked into slot
  Waiting --> NotStartable: leaves eligibility
  Granted --> Waiting: unused timeout
  Granted --> NotStartable: leaves eligibility
  Granted --> Running: working turn observed
  Granted --> Starting: new terminal first seen idle on turn zero
  Starting --> Running: idle turn continues or ungranted turn observed
  Starting --> Stopped: turn ends
  Granted --> Stopped: start observed already stopped
  Running --> Stopped: turn ends
  Stopped --> Done: finished
  Stopped --> Running: first idle launch continues or ungranted turn
  Waiting --> Running: ungranted turn observed
  NotStartable --> Running: ungranted turn observed
```

From `docket-core::slots::lifecycle::machine!` at `dc42cf17`. Refusals are omitted. `slots::reading::rank_and_report` currently ranks all ready waiting jobs. Dispatch's `launch.py::grant_for` checks the listed grant and its expiry. It does not redeem a path reservation.

### Proposed: check overlap at grant and redeem

```mermaid
---
title: "One ticket at admission, with a rival on the same path"
---
stateDiagram-v2
  state "Legend" as legend {
    lg0: added
    lg1: changed
  }
  class lg0 teal
  class lg1 orange
  s0: Not startable
  s1: Stopped with unpublished claim
  s2: Done
  s3: Open PR holds claim
  s4: Waiting
  s5: Waiting with prior claim
  s6: Granted
  s7: Granted for finishing
  s8: New launch in flight
  s9: Finishing launch in flight
  s10: Starting, idle turn seen
  s11: Running
  [*] --> s0
  [*] --> s1
  s0 --> s3: discover external open PR
  s0 --> s4: becomes startable
  s1 --> s2: merge with current tip, close or discard
  s1 --> s3: confirm open PR
  s1 --> s5: coordinator asks for a finishing turn
  s3 --> s2: merge with current tip, close or discard
  s3 --> s5: coordinator asks for a finishing turn
  s4 --> s0: leaves eligibility
  s4 --> s6: clear and ranked into a slot
  s5 --> s1: leaves eligibility
  s5 --> s7: overlapping turn is inactive
  s6 --> s0: leaves eligibility
  s6 --> s4: unused grant lapses or new input blocks the unused grant
  s6 --> s8: launcher redeems once
  s7 --> s1: leaves eligibility
  s7 --> s5: unused grant lapses or new input blocks the unused grant
  s7 --> s9: launcher redeems once
  s8 --> s4: proved no start can still occur
  s8 --> s1: observed stopped
  s8 --> s10: first idle turn seen
  s8 --> s11: observed working
  s9 --> s1: observed stopped
  s9 --> s5: proved no start can still occur
  s9 --> s11: observed working
  s10 --> s1: observed stopped
  s10 --> s11: idle turn begins work
  s11 --> s1: turn stops
  class s1 orange
  class s3 orange
  class s4 orange
  class s5 orange
  class s6 orange
  class s7 orange
  class s8 teal
  class s9 teal
```

From the spec's admission table. The chart gives a view of the slot and path claim together. `Open PR holds claim` is not a new PR state. `Waiting with prior claim` is a finishing wait with an existing claim, not an extra slot or queue. The two initial states cover new and already-in-flight situations on install. The model uses two competing jobs on the same path and includes external PR discovery. A slot read fires readiness, rank, lapse, and invalidation. The launcher fires redemption. Herdr observations fire started/stopped. Reconciled PR or discard facts fire claim transfer/release. No approval event changes.

TLC reached 216 states and 1,050 steps with no rule failure. It checked that overlapping active grants/turns cannot coexist, a new grant needs clear inputs, redemption needs current clear inputs and a prior grant, an idle-starting or running job is not preempted, and an existing claim cannot disappear on stop, handoff, or failed finishing launch. It also checked types and no deadlock. The view omits other-job actions and unseen input changes that leave this ticket in the same label. The model does not simulate wall-clock timing, Git diff, two sources disagreeing about a head SHA, disjoint rank order, record-only operation, one-use launch recovery after a process crash, or the existing ungranted-start accounting. Those are fixture or integration tests in the spec.

Model files in `/tmp/docket-p9m.19-model/`: `Collision.tla`, `Collision.cfg`, and `view.mjs`. Re-run from that directory: `~/.agents/skills/statechart/scripts/statechart Collision.tla --config Collision.cfg --view view.mjs --out rerun`.

Formal check: recommended. Concurrent readers must not issue two active same-target grants for one exact path, and a stopped-to-PR handoff must not create an admission gap. Check the property against actual code and re-run the launch race with an interrupted process.

## Flows

### Wait without holding the slot

```mermaid
sequenceDiagram
  participant R as Capacity read
  participant I as Ticket and PR observations
  participant H as Wait history and machine lock
  participant C as Coordinator
  R->>I: read declared paths and pinned PR footprint
  R->>H: take lock, reconcile observations and existing claims
  R->>H: Waiting plus Read with overlap, record blocker
  R-->>C: ticket waits for PR and named path
  R->>H: Waiting plus Read for disjoint job, grant
  Note over I: approved PR lands through normal merge flow
  R->>I: confirm settlement and target includes merge
  R->>H: release landed claim, rank original waiting job
  R-->>C: a slot is now granted
```

If the PR snapshot is unreadable or too old, no new grant for the target. The wait is neither a manual hold nor proof of a real conflict. The existing path to `Not startable` still handles removed Go, holds, or parking.

### Redeem, start, and keep the claim until handoff

```mermaid
sequenceDiagram
  participant L as Launcher
  participant R as Capacity read
  participant H as Wait history and machine lock
  participant T as Herdr and close-out observations
  L->>R: redeem by grant identity with latest facts
  R->>H: recheck under lock
  alt New facts block an unused grant
    R->>H: Granted to Waiting, release unused claim and rerank
    R-->>L: no launch
  else Still clear
    R->>H: Granted to Launch in flight, record launch identity
    L->>T: start once
    T-->>R: matching turn observed idle, working, or stopped
    R->>H: apply existing Starting, Running, or Stopped accounting
    T-->>R: turn stops, or report arrives before PR is observed
    R->>H: free slot, retain claim
    T-->>R: pinned open PR or confirmed discard observed
    R->>H: transfer or release claim without a gap
  end
```

If nothing starts and the launcher proves it cannot still start, return to Waiting. If launch outcome is uncertain, keep the claim until the existing launch can be reconciled. An unused grant can lapse and release; a consumed launch cannot lapse as if unused. If an already open PR needs a fix, keep its prior claim, use the finishing rule on the next read, and let only one of the overlapping active turns start. Confirmation of a retarget, merge, close, or discard changes membership at the next read. None of these actions approves a PR.

## UI

Skipped: the spec changes no page. The proposed diagnostic is for the existing coordinator capacity interface. Any window presentation is a separate design decision.

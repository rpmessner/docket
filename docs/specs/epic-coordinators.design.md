# Design pack: one coordinator per initiative

[Spec](epic-coordinators.md) · docket-8i6 · Docket `b483e02` · skills `4ec5b6c` · hooks `6cba836`.

A and B are top-level epics in the same main checkout. **Repo** is its unscoped coordinator. **Global** is outside the checkout. The key distinction: the coordinator that owns a build does not necessarily own its ticket’s next build. Only Repo merges.

**Legend:** + green = added, ~ amber = changed, − = removed. Red marks a rule violation, not a proposed state to implement. Unmarked steps already exist. In an all-new chart every arrow is new. Paths below start at `crates/docket-core/src/` or `crates/docket-window/src/` unless qualified. Script names refer to `dispatch/scripts/` or the dotfiles hooks.

## Data

Skipped: the spec changes no table or column. No migration or backfill.

| Now | Proposed |
| --- | --- |
| Herdr `Labels` reads `role`, `ticket`, `scratch`. `role=coordinator` is checkout-wide. | + `scope=A` on an initiative coordinator, never on Repo. ~ Group live and ended coordinators by main checkout and scope. − Treating all such labels in a checkout as competitors. No extra `owner-chat`. |
| `Model.routes` maps root to `Link`. Ready receipts sync one address per root. | ~ Resolve by ticket and scope, track the intended destination of each batch. Keep Repo’s route distinct from global coverage. Derive coverage from live observations, never save it on the ticket. |
| Parent links in Git. Local holds have `by`. Primary claim is status, not an address. `builds/<id>/loop.md` identifies the launch. | ~ Join active build and holder to the live scope for existing work. No new ticket, claim, hold, Go or step fields. Moving changes ancestry, not the loop. |
| Owner Approve identifies a pull, head and time. `gates.json` records a build’s checks. | + Handover note or message identifies the approved pull and head. ~ Repo verifies approval order and current combination. Neither handover nor gate output grants approval. No new approval format. |
| Script locks protect individual records and specific operations. | + Common lock for main-checkout Git operations. No per-epic index, branch or capacity pool. |

From: `herdr.rs::Labels`, `coordinator.rs::resolve_at`, `model.rs::refresh_routes`, `wake.rs::Receipts`, `pickup.rs::Hold`, `graph.rs::stale_claim`, `pull.rs::Approval`, `launch.py::start`, `closeout.py::regate`.

## State

### Now: one project link

```mermaid
stateDiagram-v2
  [*] --> Offline
  Offline --> Offline: Unavailable
  Offline --> Own: Found
  Offline --> Covered: Fallback
  Offline --> Choose: Candidates
  Offline --> Trouble: DeliveryProblem
  Offline --> Uncovered: Empty
  Offline --> Ended: Hangup
  Uncovered --> Starting: Start
  Covered --> Starting: Start
  Ended --> Starting: Resume
  Ended --> Starting: Fresh
  Own --> Focusing: Focus
  Choose --> Choose: Select
  Covered --> Choose: Select
  Uncovered --> Choose: Select
  Ended --> Choose: Select
```

From: `coordinator/link.rs` at `b483e02`. Generated from accepted `machine!` rows, expanding alternatives. `Link::state` projects each observation from Offline, so the seven observation rows that accept every source appear once each. Busy and other refusals omitted. `Config::link` selects the latest matching finished terminal for recovery (129 or 143). Covered grants no Focus.

`Config::resolve_at` checks parking first. One reachable repo label wins. With none, a valid legacy hint can win. A missing or single unreachable coordinator can fall back to Global. Ambiguity and role conflict block that fallback. An unreadable snapshot is not evidence of absence. `coordinator/global.rs` keeps Global outside configured repos. No initiative lifecycle exists today.

### Proposed: + one lifecycle per initiative

```mermaid
stateDiagram-v2
  s0: None
  s1: Starting
  s2: Live
  s3: Conflict
  s4: Ended
  s5: Retiring
  [*] --> s0
  s0 --> s1: Owner starts
  s1 --> s0: Launch failed
  s1 --> s2: Launch confirmed
  s2 --> s3: Second label
  s2 --> s4: Terminal ended
  s2 --> s5: Epic closed and README done
  s3 --> s2: One label remains
  s4 --> s1: Owner resumes
  s5 --> s0: Session exits
  classDef added fill:#dcfce7,stroke:#15803d,color:#14532d
  class s0,s1,s2,s3,s4,s5 added
```

From: `Life` (spec lifecycle). Owner Start or Resume invokes the launcher. Herdr confirms the scoped terminal, reports failure or exit, or exposes a duplicate. Count only this scope. Conflict ends when exactly one remains. Only Live may receive new initiative work, subject to reachability. Closure **and** README completion trigger handover before exit. No automatic start. This chart does not replace the footer’s separate busy and error states.

TLC: 6 states, 9 steps. Fallback and absence of deadlock hold with Repo available. The table gives no close transition from Ended or Conflict. Resume after closure is not established by this check.

### Now: approval, no shared handover queue

```mermaid
stateDiagram-v2
  Mergeable --> Approved: Approve
  Pending --> Approved: Approve
  Draft --> Approved: Approve
  Failing --> SentBack: SendBack
  Conflicts --> SentBack: SendBack
  MissingEvidence --> SentBack: SendBack
  SentBack --> SentBack: Retry
```

From: `pulls/decision.rs` at `b483e02`, generated from accepted `machine!` rows. Each listing supplies the starting state. Checking has no accepted action. Approve saves an owner decision, not a merge. `closeout.py::PLANS`, `require_approval` and `regate` check one build at a time. `approved` prints a pinned command. The coordinator executes it separately (`docs/coordinator.md`).

### Proposed: + Repo merge queue, ~ who acts after approval

```mermaid
stateDiagram-v2
  s0: Approved
  s1: Queued
  s2: Merging
  s3: Sent back
  s4: Merged
  [*] --> s0
  s0 --> s1: Handed to repo
  s1 --> s2: Both gates pass
  s1 --> s3: Gate fails
  s2 --> s4: Repo merges and tells owner
  classDef added fill:#dcfce7,stroke:#15803d,color:#14532d
  classDef changed fill:#fef3c7,stroke:#b45309,color:#78350f
  class s1,s2,s3 added
  class s0,s4 changed
```

From: `Queue` (spec merge table). “Owner” on the last arrow means the **owning coordinator**. The first item has the earlier approval. Either handover may arrive first. Repo holds the later item until the first merges or is returned. Only Repo can advance the gates and merge. A return ends this attempt, not the owner’s approval history.

TLC: 16 states, 23 steps. Approval order, serial merging, repo-only merge and first-item tip notification hold. The chart projects the first item, hiding 15 steps within labels, including second-item actions and terminal waits. Both heads are fixed. Passing both checks is one event. The model cannot identify which build caused a combination failure or guarantee delivery of a tip after a crash.

### Proposed: ~ routing across changes of owner

```mermaid
stateDiagram-v2
  s0: Ready in A
  s1: A ended
  s2: Held by A
  s3: Moved to B
  s4: Unparented
  s5: Global only
  s6: Held by A under B
  s7: Repo merged for absent A
  s8: No destination
  [*] --> s0
  s0 --> s1: LoseA
  s0 --> s2: Hold
  s0 --> s3: Move
  s0 --> s4: Unparent
  s1 --> s5: LoseRepo
  s1 --> s7: Merged
  s2 --> s6: MoveHeld
  s5 --> s8: LoseGlobal
  s6 --> s3: Retire
  classDef changed fill:#fef3c7,stroke:#b45309,color:#78350f
  classDef breaks fill:#ffecee,stroke:#e72e3b,color:#991b1b
  class s0,s1,s2,s3,s4,s5 changed
  class s6,s7,s8 breaks
```

From: `Routes`, decisions 9–11. TLC reached 9 states in 13 steps. Four terminal waits omitted. Ready, HeldStays, SingleActor and NoDeadlock hold. SingleActor checks one routing decision, not delivery across retries. Three literal rules fail (shortest paths):

1. **OnlyCurrentEpic**: 0 Ready in A → 1 Hold → 2 MoveHeld. A now receives a B ticket’s build notice. Resolved by the explicit running-build exception in decision 11. The unheld Move path goes to B.
2. **NeverMerger**: 0 Ready in A → 1 LoseA → 2 Merged. Following “else repo” sends Repo its own merge. Suppressing that message alone does not assign retirement. Open.
3. **Delivered**: 0 Ready in A → 1 LoseA → 2 LoseRepo → 3 LoseGlobal. No reachable addressee exists. Decision 43 retains an undelivered receipt, not a guarantee of delivery. Open.

### Proposed: + shared exclusion

```mermaid
stateDiagram-v2
  s0: Free
  s1: Locked
  [*] --> s0
  s0 --> s1: Acquire
  s1 --> s0: Release
  classDef added fill:#dcfce7,stroke:#15803d,color:#14532d
  class s0,s1 added
```

From: `Shared`, decisions 4, 7, 12, 14 and 17. TLC: 108 states, 192 steps. Two initiatives, one repo, one remaining slot. All four live-scope subsets partition three ordinary tickets. At most one writer enters, at most one launch consumes the slot, and no scoped actor merges, installs or relaunches. Assumes exclusive admission and registration before release. The diagram collapses actor and task choices. It models critical sections, not an instruction to hold a Git lock throughout an install. No cross-repo race, fairness, process death or real hook execution checked.

**Formal check: recommended.** Keep these properties checked against implementation with `create-formal-verification-skill`: one writer and one slot winner, one actionable recipient even after a retry, and no merge except by Repo for a currently approved head on the tested base.

Reproduce on the review machine (scratch files, not tracked). The chart text above uses delta colors and a shared legend. `Routes` exits nonzero for the three counterexamples.

```sh
cd /tmp/docket-8i6.PWASTH
out=$(mktemp -d)
for m in Life Queue Shared Routes; do
  nice -n 19 ~/.claude/skills/statechart/scripts/statechart "$m.tla" --config "$m.cfg" --view view.mjs --out "$out/$m"
done
```

## Flows

### Ready notice

**Now:** `model.rs::coordinator` picks one address per root. `wake.rs::collect_ready` batches unclaimed tickets without slot waits, defers unreadable inputs and skips parked or starting projects. `attempt_wake` rechecks the route. A changed address gets catch-up, not the old paste. `pickup.rs::dispatch` ranks running work and waits ahead of Unclaimed.

**Proposed**

```mermaid
sequenceDiagram
  actor Owner
  participant W as Window
  participant D as Docket and Herdr snapshot
  participant A as Initiative A
  participant R as Repo
  Owner->>W: Approve work
  W->>D: Read ready tickets and shared slot waits
  D-->>W: Eligible A and unparented tickets
  W->>D: ~ Resolve each ticket and recheck before send
  alt A reachable and unique
    W->>A: + Ready for A only
    W->>R: ~ Ready for unparented only
  else A absent or unreachable
    W->>R: ~ Ready for both if Repo reachable
  else Another A label appears
    D-->>W: + Lifecycle Second label
    W->>R: + A conflict warning and eligible tickets
    D-->>W: + Lifecycle One label remains after removal or exit
  end
  Note over W,R: ~ A changed destination gets a fresh batch, not a second paste
  Note over A,R: + Shared Acquire, recheck slot and scope, register winner, Release
```

~ No Repo: try Global under existing coverage rules. `capacity.rs::slot_waits` currently ranks across the repo before launch. `launch.py::start` requires `capacity.next` for ordinary starts and reads capacity before its checkout lock. One free slot can therefore exclude B before either coordinator races. Decision 7 needs a scoped eligibility check and an atomic shared limit check, not two independent copies of `next`. No destination: see Delivered. Do not treat an uncertain send as proof of failure. `go-state.py::main` and `stalled-go.py` must agree with delivery, not wake both coordinators for the same report.

### Approved pull through merge

**Now:** `pulls.rs::confirmed_merge` and the approval completion handle either arrival order. The notification goes to the successful approval recipient unless it matches the inferred holder. `merge_holder` uses a unique matching hold or cached evidence. `wake.rs::attempt_wake` skips a replacement address. This is a proxy for the merger, not proof of who merged. With separate publishers and mergers it can suppress the very coordinator that must retire.

**Proposed**

```mermaid
sequenceDiagram
  actor Owner
  participant W as Pull requests
  participant A as Initiative A
  participant R as Repo queue
  participant G as Git and gates
  Owner->>W: Approve current head
  W->>R: ~ Approved for action
  W-->>A: + Approved for information only
  A->>R: + Queue Handed to repo by note or message
  R->>W: Verify Approve and head in approval order
  R->>G: + Gate waiting combination and re-gate against current base
  alt Gate fails
    R-->>A: + Queue Gate fails, return for repair
  else Head changed
    R-->>A: Stop and require fresh Approve
  else Both gates pass
    G-->>R: + Queue Both gates pass
    R->>G: Merge pinned head alone
    G-->>R: Queue Merged and new tip
    R->>R: ~ Install and relaunch from integration
    R-->>A: + New tip for retirement
    A->>G: ~ Retire own build under shared Git lock
  end
```

− No self-notification to the merger. + Treat the tip and merged observation as one retirement obligation. If A is gone, the fallback conflicts with the exclusion above. A scoped merge attempt is refused even when its head has Approve. − `dispatch/global.md` currently permits approved merges for covered ticket repos. Under decision 4 Global reports the gap instead and waits for Repo.

### Move A’s ticket to B

**Now:** `launch.py` records Coordinator, sets primary status and holds siblings. `crates/docket-cli/src/write.rs` takes `by` from the terminal. `question/delivery.rs::answer_result` first tries a verified original asker, then a coordinator pointer, except for parked or unconfigured routes. Changing parent alone does not change a root route.

**Proposed**

```mermaid
sequenceDiagram
  participant D as Ticket and build records
  participant W as Notice router
  participant A as Initiative A
  participant B as Initiative B
  opt Running build
    A->>D: Hold or launch under A
  end
  D->>W: ~ Move or MoveHeld to B
  W->>D: + Check active build and reachable holder
  alt Held by live A
    W->>A: + Existing build notice only
    A->>D: Retire after Repo merges
    D-->>W: + Retire ends the exception
  else No active build
    D-->>W: + Use B immediately
  end
  W->>B: + Next eligible ready notice
  Note over W,B: ~ If B is unavailable use fallback, never notify both
```

~ Keep the private answer separate from the coordinator pointer. The routing table does not say whether the live original asker still takes priority. Do not assume a second actionable send.

### Ended coordinator and planned retirement

**Now:** `coordinator-start::existing`, `recovery` and `ensure` look for role and checkout, not initiative. `coordinator/link.rs::link` observes ended history. `coordinator/global.rs::global` resolves separate coverage. Today an ended repo terminal does not create an initiative route.

**Proposed**

```mermaid
sequenceDiagram
  actor Owner
  participant W as Coordinator line
  participant H as Launcher and Herdr
  participant A as Initiative A
  participant R as Repo
  Owner->>W: + Lifecycle Owner starts on A
  W->>H: + Start scoped coordinator only
  alt Launch failed
    H-->>W: + Lifecycle Launch failed with reason
    W->>R: ~ Keep eligible notices here
  else Launch confirmed
    H-->>W: + Lifecycle Launch confirmed for A
    H-->>W: + Lifecycle Terminal ended unexpectedly
    W->>R: + Later A notices fall back here
    Owner->>W: + Lifecycle Owner resumes A
    W->>H: + Resume matching scope and session
    H-->>W: + Lifecycle Launch confirmed or failed
  end
  opt A live at epic closure
    A->>A: + Lifecycle Epic closed and README done
    A->>R: + Hand over any open pull
    A->>H: + Lifecycle Session exits
    H-->>W: + No coordinator for A
  end
```

No automatic restart. LoseRepo and LoseGlobal are the two further loss events in the routing chart. Ending A does not change B’s link.

## UI

**Now:** one footer action follows the project selection (`connection.rs`, `docs/specs/docket.md` decision 43). **Proposed:** ~ selecting an initiative in the picker or board targets its own line. Otherwise keep project and All projects behavior. + Work approvals and the board show the actual covering coordinator beside each initiative. Example copy assumes Repo is reachable unless stated.

| State | Proposed line and action | Proposed indication on both views |
| --- | --- | --- |
| Empty | “A has no coordinator” · Start coordinator | “Covered by Repo” |
| Loading | “Checking A’s coordinator…” · wait | “Checking…” |
| Starting or focusing | “Starting A’s coordinator…” or “Focusing A’s coordinator…” · no repeat action | “Starting…” or current name |
| Live | “A coordinator: t12” · Focus | “A · t12” |
| Ended, recoverable | “A coordinator ended 5 min ago” · Resume coordinator | “Ended · covered by Repo” |
| Partial, blocked | “A coordinator t12 can’t receive notices. Check t12.” · no duplicate start | “Covered by Repo” |
| Conflict | “Two coordinators for A. Remove the extra label.” · no Focus | “Conflict · covered by Repo” |
| Launch failed | “Couldn’t start A’s coordinator: REASON” · Start coordinator after verified absence | “Covered by Repo” |
| Retiring | “A is handing open pulls to Repo…” · wait | “Handing over” |
| Global only | “A has no coordinator. Global t9 covers this repo.” · Start coordinator if eligible | “Covered by Global t9” |
| No verified route | “No coordinator reachable for A. Check Herdr.” · no blind launch | “Not connected” |

Never label a fallback as A’s Focus target. Keep the project’s parked state and single chat. Copy only: pictures, rendered critique and final appearance belong to the later design round.

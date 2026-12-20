# Design pack: Docket phone inbox

Spec: [phone-inbox.md](phone-inbox.md) · Docket source checked through `9d4c274f` · Green/teal = proposed addition. No desktop or Herdr UI changes.

- (user) Phone writes require an account and Herdr environment only the owner can use. Today's shared setup stays read-only, and the queue is shown there only if it preserves existing read access.
- (user) Pictured design questions count as needs-you and say “Review in Docket on desktop”, with no phone pick. Other supported questions and step outcomes are actionable where writes are enabled. Pull requests still pass the window's checks.
- The phone check gave no usable result. Foreground and background notices for a blocked terminal are unverified. The flows start with the owner opening Herdr's Inbox; none waits for a notice.

## Data

Skipped: the spec adds no table, column, stored field or migration. Questions and steps stay in their existing owner stores. The PR writer still publishes the existing per-head receipt and callers still read the existing verdict. Queue health, the selected revision/head, and an unsent draft are terminal memory, rebuilt or discarded on restart.

## State

### Now: existing owner transitions, unchanged

```mermaid
stateDiagram-v2
  state Questions {
    Open --> Answered: owner answers
    SetAside --> Answered: owner answers
  }
  state Steps {
    OpenStep --> Done: owner completes
    OpenStep --> CannotDo: owner declines
  }
  state Pulls {
    Mergeable --> Approved: Approve
    Pending --> Approved: Approve
    Draft --> Approved: Approve
  }
```

From the `docket_fsm::machine!` tables in `crates/docket-core/src/question.rs`, `crates/docket-core/src/repository/store/steps.rs`, and `crates/docket-window/src/pulls/decision.rs` at `9d4c274f`. Only the transitions the phone invokes are shown. The last group represents the local UI action gate, not the merge verdict; scope, current inputs and evidence also gate the window call. `Questions::respond` and `Steps::respond` guard against changed records. `Shell::approve` calls `Store::publish_checked`; the latter serializes receipt publication. The ordinary unmarked window path can return from its evidence check without a live PR fetch. The phone spec requires a live check in that case too, without weakening or changing the window path.

### Proposed: inbox interaction

```mermaid
stateDiagram-v2
  classDef teal fill:#def2e3,stroke:#277747,color:#193c25
  state "Legend" as legend {
    lg0: added
  }
  class lg0 teal
  s0: Loading
  s1: Queue
  s2: Detail
  s3: Review
  s4: Saving
  [*] --> s0
  s0 --> s1: read settles
  s1 --> s2: open row
  s2 --> s1: selection no longer current or back
  s2 --> s3: prepare action [owner and supported]
  s3 --> s2: back
  s3 --> s1: selection no longer current or confirm [owner access lost]
  s3 --> s4: confirm [owner]
  s4 --> s1: save, refuse or check result
  class s0 teal
  class s1 teal
  class s2 teal
  class s3 teal
  class s4 teal
```

Opening binds the displayed inputs; preparing opens Review only for a supported action and proved owner context. A refresh can invalidate Detail or Review. Confirm is the only route to Saving; there is no key or timer that submits again while Saving. The chart omits head movement before it is detected, the loss-of-access event itself, no-op input, and refreshes that stay in one visual state. The flow below shows where these guards apply.

The round-two TLC rerun explored 212 distinct states and 1,378 steps. Rules held: `OwnerOnly`, `PinnedAtValidation`, `ReviewThenWrite`, `SettleOnlyOnce`, `IncompleteIsNotIdle`, `NoDeadlock`. The model uses one selected item and two PR heads. The owner flag starts as either true or false, and a pictured design row cannot enter Review. Questions and steps share one ordinary action in the model. It does not prove OS isolation, the forge-to-disk race after the final read, or phone behavior. Verify those separately as described in the spec.

Scratch: `/tmp/docket-ynu-statechart.eUHHfM/`. Rerun locally with a fresh output folder:

```sh
cd /tmp/docket-ynu-statechart.eUHHfM
~/.claude/skills/statechart/scripts/statechart Inbox.tla --config Inbox.cfg --view view.ts --out rerun
```

Formal check: recommended. For each receipt a phone action saves, the authorized owner explicitly confirmed that exact displayed URL and head, and the final live check saw that same head; a later push cannot transfer the receipt to another head.

## Flows

### Arrive, answer a question, or finish a step

```mermaid
sequenceDiagram
    actor Owner
    participant Herdr as Herdr phone and core
    participant Inbox as Docket inbox
    participant Docket as Existing Docket operations
    participant Records as Owner record store
    Inbox->>Docket: Load questions, steps and pull candidates
    Docket-->>Inbox: Snapshots and health — read settles
    Inbox-->>Herdr: OSC 7501 blocked when rows need attention
    Owner->>Herdr: Open phone Inbox and select terminal, without waiting for a notice
    Herdr->>Inbox: Terminal input — open row
    alt Pictured design question
        Inbox-->>Owner: Review in Docket on desktop — no pick
    else Owner access not proved
        Inbox-->>Owner: Owner access required — no editor or write
    else Owner access proved and action supported
        Owner->>Inbox: Prepare — Review
        alt Owner explicitly confirms and access still holds
            Owner->>Inbox: Confirm — Saving
            Inbox->>Docket: Submit action with the shown revision or snapshot
            alt Current and allowed
                Docket->>Records: Question Answer or Step Complete or Decline
                Docket-->>Inbox: Saved, with notice delivery result
            else Record changed or check refused
                Docket-->>Inbox: Refused, nothing written
            end
            Inbox-->>Owner: Settle, refresh list and update status
        else Owner cancels, access is lost or refresh invalidates Review
            Inbox-->>Owner: Leave Review without writing
        end
    end
```

### Approve a pull request

```mermaid
sequenceDiagram
    actor Owner
    participant Inbox as Docket inbox
    participant Approve as Shared Docket owner approval
    participant Forge as Live forge
    participant Store as Existing receipt store
    participant Guard as Existing merge guard
    Owner->>Inbox: Open PR — Detail with full head A
    alt Owner access not proved
        Inbox-->>Owner: Owner access required — no Review or write
    else Owner access proved
        Owner->>Inbox: Prepare — Review A
        alt Refresh detects changed or unreadable inputs before confirmation
            Inbox-->>Owner: Return to Queue without writing
        else Owner confirms while authorized
            Owner->>Inbox: Approve this head — Saving
            Inbox->>Approve: Pinned checkout, URL, A and evidence inputs
            Approve->>Forge: Final live head and eligibility check under publication locks
            alt Head is B or inputs fail recheck
                Approve-->>Inbox: Refused, no receipt
                Inbox-->>Owner: Settle and redraw, never select B for approval
            else Head is A and all checks hold
                Approve->>Store: Pull Approve — publish only for A
                Approve-->>Inbox: Receipt outcome and existing notice path
                Inbox-->>Owner: Settle and redraw
                Guard->>Forge: Read current head at merge time
                Guard->>Store: Use existing Docket verdict, not terminal state
            end
        else Owner cancels or owner access is lost
            Inbox-->>Owner: Leave Review without writing
        end
    end
```

## UI

Text mockups only, as requested. These are draft views of the new terminal, not screenshots of the phone app or a pictured design pick. Buttons below are key-selected terminal controls, not Herdr app buttons.

### Loading and queue

```text
Docket Inbox
Checking Docket…
```

```text
Docket Inbox                 Needs you: 4

QUESTIONS
> docket · Which date should we use?
  docket · Pick a layout
    Review in Docket on desktop
YOUR STEPS
  docket · Check the empty list
PULL REQUESTS
  docket #42 · Add the export

Up/Down Select   Enter Open   r Refresh
```

The desktop-only row counts but offers no phone answer. The queue and needs-you status still work in a read-only session that preserves existing read access. The editors and Review screens below are available only in a verified owner-only setup.

```text
Docket Inbox
Nothing needs you

r Refresh
```

```text
Docket Inbox                 Needs you: 1
Some items couldn't be checked
Pull requests unavailable · r Refresh

QUESTIONS
> docket · Which date should we use?
```

```text
Docket Inbox
Some items couldn't be checked
No waiting items confirmed
Pull requests unavailable · r Refresh
```

```text
Docket Inbox
Couldn't read Docket

r Refresh
```

### Detail and review

```text
Question · docket
Which date should we use?
Use the date the report was filed.

Answer: 19 Dec
> Review answer
Esc Back
```

```text
Review answer · docket
Which date should we use?
19 Dec

> Back           Send answer
Esc Back
```

```text
Your step · docket
Check the empty list
Expected: No placeholder rows.
Then: Tell the coordinator your result.

Result (optional): No rows
> Review Done       Cannot do…
Esc Back
```

```text
Review step · docket
Check the empty list
Result: No rows

> Back           Mark done
Esc Back
```

```text
Review step · docket
Check the empty list
Reason: Test repo unavailable

> Back           Cannot do
Esc Back
```

```text
Pull request · docket #42
Add the export
https://github.com/example/docket/pull/42
Head:
0123456789abcdef0123456789abcdef01234567

> Review approval
Esc Back
```

```text
Review approval · docket #42
Add the export
https://github.com/example/docket/pull/42
Head:
0123456789abcdef0123456789abcdef01234567

> Back           Approve this head
Esc Back
```

```text
Question · docket
Pick a layout
Review in Docket on desktop

Esc Back
```

```text
Docket Inbox
Owner access required
Open Docket on desktop to act on this item.

Esc Back
```

### Saving and redraw

```text
Docket Inbox
Saving…
```

```text
Docket Inbox
Approved for this head · docket #42
Nothing needs you

r Refresh
```

Question and step success copy: “Answer saved”, “Step marked done”, or “Cannot do saved”. If the notice fails, add “Saved; notice not delivered”. If the write result is unknown, say “Check the record before trying again” instead of asserting either result.

```text
Docket Inbox
Pull request changed. Nothing approved.
Review the new head.

PULL REQUESTS
> docket #42 · Add the export

Enter Open   r Refresh
```

Text-capture critique: headings and a selection marker give the scan order without color; project labels and whitespace group rows; a full head sits on its own wrapped line; evidence and long instructions belong in Detail, not the queue. Back is the default on Review to prevent an extra Enter from saving. Refusal copy distinguishes “nothing approved” from an unknown outcome and names the next action. Color, real terminal cell widths, wrapping under font scaling, screen-reader behavior, and phone key-bar reach are unverified. The mockups do not establish mobile visual approval; check those on a real phone in the later design round.

# Design pack: docket

Spec: `docs/specs/docket.md` · Drawn at: docket `aad035f`, dotfiles `0d5a08f` · Legend: green = added,
amber = changed, red = removed

## Data

No database table exists or is added; the skip test holds. The records are files, so the same question is
answered for files: which record kinds exist and how they point at each other.

From: the ticket format contract in dotfiles `builds/dot-vi4.1/report.md` and real files in `tickets/`.
The question record and the `stage` key are proposed.

```mermaid
erDiagram
    TICKET ||--o{ TICKET : "parent of"
    TICKET }o--o{ TICKET : "blocked_by"
    TICKET ||--o{ DOCUMENT : "builds/<id>/"
    TICKET |o--o{ QUESTION : "concerns ticket"
    PULL |o--o{ QUESTION : "concerns pull request"
    QUESTION }o--o{ DOCUMENT : "evidence"
    QUESTION }o--o{ TICKET : "evidence"
    TICKET {
        string id
        string title
        string type
        string status
        int priority
        string parent
        list blocked_by
        list related
        list labels
        date created
        date closed
        string close_reason
        string stage "+ optional, free text"
    }
    TICKET ||--o| GO_MARK : "joined on read"
    GO_MARK {
        string id "filename in common Git dir under docket/go"
        string by "owner"
        datetime at "UTC"
    }
    QUESTION {
        string id "+ new record"
        string ticket "ticket ID unless pull is present"
        string pull "canonical GitHub URL, confirm only"
        string kind "+ confirm, choice, multi, text"
        list options "+"
        string recommend "+"
        string asked_by "+ session name and terminal"
        string status "+"
        datetime created "+"
        datetime answered "+"
        string answer "+"
        text history "+ appended, never rewritten"
    }
    DOCUMENT {
        string path "fixed layout, unchanged"
    }
```

| Change | What it does | Reversible | Existing files touched |
| --- | --- | --- | --- |
| `stage` key on tickets | Optional; absent on every existing ticket | Yes, delete the key | None |
| `docket/go/<id>` in the common Git directory | Direct approval; epic descendants inherit without copies | Yes, clear the mark | No tracked files |
| `docket/build-limit` beside `go/` | Repo cap shared across worktrees; global cap stays in user config | Yes, clear the limit | No tracked files |
| `questions/` folder | New record kind | Yes, delete the folder | None |
| Hold status dropped | Was unused | Yes | 0 of 943 tickets use it |

## State

### Ticket status

Now. From: the status values and verbs in the format contract report (foreman's code was not re-read for
this pack).

```mermaid
stateDiagram-v2
    [*] --> open: "new"
    open --> in_progress: "update --status in_progress"
    in_progress --> open: "update --status open"
    open --> closed: "close --reason"
    in_progress --> closed: "close --reason"
    closed --> open: "reopen"
    open --> parked: "update --status parked"
    parked --> open: "update --status open"
```

Proposed: the same without the hold state.

```mermaid
stateDiagram-v2
    classDef removed fill:#6b1f1f,stroke:#e07b7b,color:#ffffff
    [*] --> open: "new"
    open --> in_progress: "update --status in_progress"
    in_progress --> open: "update --status open"
    open --> closed: "close --reason"
    in_progress --> closed: "close --reason"
    closed --> open: "reopen"
    parked: "parked (removed, unused)"
    class parked removed
```

### Question (new)

Not yet model-checked: `/statechart` is user-invoked. The chart is the spec's table as written. Rules to
check are the six under that table.

```mermaid
stateDiagram-v2
    classDef added fill:#1f5f2f,stroke:#7bc77b,color:#ffffff
    [*] --> Open: "asker creates it"
    Open --> Answered: "The owner answers"
    Open --> SetAside: "The owner picks not now"
    SetAside --> Answered: "The owner answers"
    Open --> NeedsEvidence: "The owner asks for more evidence"
    SetAside --> NeedsEvidence: "The owner asks for more evidence"
    NeedsEvidence --> Open: "asker adds evidence"
    Answered --> Open: "The owner changes the answer"
    Open --> Withdrawn: "asker withdraws it"
    SetAside --> Withdrawn: "asker withdraws it"
    NeedsEvidence --> Withdrawn: "asker withdraws it"
    class Open,SetAside,NeedsEvidence,Answered,Withdrawn added
```

What fires each event: `docket question new`, `withdraw` and adding evidence are run by the asking agent;
answering, "not now", "ask for more evidence" and "change answer" are clicks on the card.

Formal check: recommended, because an answered merge question is a permission. Property: a pull request is
merged only if a `confirm` question naming it is in `Answered` with an accepting answer, and no later
reopening exists.

## Flows

Approve looks up a confirmation by exact URL. It accepts the displayed open question or
writes an accepted `confirm` with `pull` and the same URL in evidence under the write lock.
Already accepted requests show the receipt. The ticket hint is independent of publication,
even when the pull request adds the ticket. No ticket is written.

### An agent asks, the owner answers on the card

```mermaid
sequenceDiagram
    actor Owner as The owner
    participant A as Asking session (agent in Herdr)
    participant C as docket command line
    participant F as questions/ files
    participant W as docket window
    participant H as Herdr (hc)
    A->>C: docket question new (ticket or pull, kind, ask, evidence)
    C->>F: write the question file
    Note over C,F: Question: asker creates it (to Open)
    A->>C: docket question wait <id>
    F-->>W: file change seen, card appears
    Owner->>W: reads the evidence in the drawer, clicks an answer
    W->>F: write the answer and a history entry
    Note over W,F: Question: the owner answers (Open to Answered)
    W->>H: hc send <asker terminal> the answer
    H->>A: message arrives
    F-->>C: wait sees the status change
    C-->>A: prints the answer, exit 0
```

### Failure path that matters most: the asker's terminal is gone

```mermaid
sequenceDiagram
    actor Owner as The owner
    participant W as docket window
    participant F as questions/ files
    participant H as Herdr (hc)
    participant A2 as A later session
    Owner->>W: clicks an answer
    W->>F: write the answer and a history entry
    Note over W,F: Question: the owner answers (Open to Answered)
    W->>H: hc send <asker terminal>
    H--xW: no such terminal
    W-->>Owner: "Answered · not delivered: no such terminal. The answer is saved."
    A2->>F: docket question show <id>, or wait
    F-->>A2: the recorded answer
```

### Reading the graph

```mermaid
sequenceDiagram
    participant W as docket window
    participant K as core library
    participant T as tickets/ files
    participant H as Herdr (hc)
    W->>K: graph for repo and epic
    K->>T: read ticket files
    K->>H: hc ls, labels ticket=<id> (skipped if Herdr is absent)
    K-->>W: nodes with state, layers, rows, routed edges
    T-->>W: a file changes
    W->>K: graph again, redraw within one second
```

## UI

Mockups are the two working prototypes; no separate mockup files were built.

Layout does not move on hover or focus. Every hover- or focus-revealed control (copy ID, row actions, chip
extra buttons) reserves its width and height at rest and shows or hides by opacity. Hover and selection
outlines are drawn inside the box or as a ring, never as an added border width. The shared rule sits in
`crates/docket-window/src/kit.rs`; `input_tests/reveal_bounds.rs` checks every labelled element's bounds
before and during hover.

- Interim Herdr view, `mod/` on branch `feat/interim-herdr-view`: the Dashboard, Graph and Questions
  screens and the drawer, on real tickets. The owner accepted it ("the prototype looks good to me").
- Native window probe, branch `probe/gpui-window`: the Graph screen in a standalone GPUI window with pan,
  zoom and click highlight. The owner accepted it ("window looks good, seems to match what we had in herdr").

Screen states and their words are in the spec's table. Not done: a `ux-critique` pass on the rendered
screens. Known gaps the build should close, from building the prototypes:

- The interim view's drawer covers the selected node when the graph is scrolled right.
- Answered cards and waiting cards share one list; the spec keeps that, with waiting first.
- The probe has no title on its window.

## Not drawn

- The command-line surface (it is a table of verbs in the spec, not a flow).
- The cutover, which is a checklist across three repos.

# Design checks for [agent messages](spec.md)

Docket 1ac434d. The diagrams describe the proposal. Green states are new. No existing transition changes.

## Data

No database table, migration or backfill. Today `question/record.rs` stores what an agent asks and the owner’s reply. `repository/store/steps.rs` stores requests for action. Neither represents the agent’s answer to the owner. Proposed addition: one file per message. A ticket reference is optional and does not own the message.

```mermaid
erDiagram
  TICKET o|--o{ MESSAGE : "mentioned by"
  TICKET { string id }
  MESSAGE {
    string id PK "+ generated"
    string author "+ agent"
    string ticket "+ optional"
    string asked "+ owner's words"
    string title "+ subject"
    string body "+ Markdown"
    string evidence "+ optional list"
    string created "+ timestamp"
    string state "+ owner status"
    string prior "+ restore target"
    string dismissedAt "+ starts retention"
  }
```

## State

Today there’s no message machine. `question.rs` reserves answering for the owner. `steps.rs` reserves completion and decline for the owner. The new machine fires no events on either. Absent and Expired mean no file, not additional mailbox views.

```mermaid
stateDiagram-v2
  s0: Absent
  s1: Unread
  s2: Read
  s3: Saved
  s4: Dismissed
  s5: Expired
  [*] --> s0
  s0 --> s1: Agent files
  s1 --> s2: Open
  s2 --> s1: Mark unread
  s2 --> s3: Save
  s2 --> s4: Dismiss
  s3 --> s2: Move to inbox
  s3 --> s4: Dismiss
  s4 --> s2: Restore [was Read]
  s4 --> s5: After 30 days
  s4 --> s3: Restore [was Saved]
  classDef added fill:#184432,color:#ffffff
  class s1,s2,s3,s4 added
```

Source: TLC, `.pi/model/checked/chart.mmd` in the throwaway worktree. Rerun there from `.pi/model` with `~/.agents/skills/statechart/scripts/statechart Inbox.tla --config Inbox.cfg --view view.ts --out second`. Seven states, twelve steps. Valid states, recoverability, no deadlock, saved retention, exact restore and expiry only from Dismissed passed. The model treats day 30 as an event. It does not test a clock, permissions, disk failures or concurrent writes. Formal check recommended before shipping: only the owner can change status, and cleanup cannot delete a restored record.

## Flow

```mermaid
sequenceDiagram
  participant Agent
  participant D as Docket
  participant F as Local files
  participant You
  Agent->>D: File with a ticket or quoted question
  D->>F: Create unread message
  You->>D: Open, mark unread or open again
  D->>F: Update status without changing body
  You->>D: Save, move to inbox, dismiss or restore
  D->>F: Check current status and write change
  alt Write failed
    D-->>You: Keep message and offer Retry
  else Written
    D-->>You: Refresh list and count, offer Undo
  end
  D->>F: On cleanup, delete only if still dismissed for 30 days
```

## UI

[Report and pictures](report.md): Inbox separates the list and reader. For you groups the answer and controls in one card (Law of Common Region). Both show Saved. Read full message reveals the remaining notes. The three message filters never change the underlying questions or steps.

| Situation | Both options |
|---|---|
| Loading | Keep the last list. After 200 ms show “Reading messages…” |
| Empty | “No messages yet.” In Saved: “Save a message to find it here.” In Dismissed: “Dismissed messages stay here for 30 days.” In For you keep any outstanding requests visible. |
| Partial | “Some messages couldn’t be read. Retry.” Keep readable rows and indicate an incomplete count. |
| Error | “Couldn’t save this message. Retry.” Name the failed action and leave selection and status alone. |
| Success | “Saved. Undo” or “Dismissed. Undo”. Refresh counts. Restore remains available in Dismissed. |

Critique: adjusted the viewport to avoid cutting a List row, raised body type to 16/24, distinguished Save from Dismiss, clarified the unread badge and disclosure, and increased selected time contrast. See report for measurements.

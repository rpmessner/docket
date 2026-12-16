# Design pack: quoted requests

[Proposal](#your-own-requests-start-approved--proposal) · docket c97e4ad · + new, ~ changed. No product changes in this round.

## Data

No SQL tables. This is the proposed relationship between local records, not a migration of Git ticket files.

```mermaid
erDiagram
    TICKET ||--o| GO : has
    TICKET ||--o| REQUEST : records
    GO {
        string by "~ owner or owner_request"
        string at
    }
    REQUEST {
        string ticket_id "+ new record"
        string quote "+ written once"
        string terminal "+ observed session"
        string at "+ filing time"
    }
```

From `ticket.rs` GoMark and `repository/store.rs` edit_go. Today the direct mark can be removed. Proposed: retain the original request independently after removal. No backfill. Old readers that only accept Owner must be upgraded before writing the new source. Never convert a message into an owner click on downgrade.

## State

Today, relevant edges from `repository/write/decision.rs` machine at c97e4ad, omitting Review and self-loops:

```mermaid
stateDiagram-v2
    Unmarked --> Go: Approved
    Backlog --> Go: Approved
    Unmarked --> Backlog: NoApproval or Deferred
    Go --> Backlog: NoApproval or Deferred
```

Proposed request path (+ cyan in the UI, green here). Existing owner approval stays separate.

```mermaid
stateDiagram-v2
  s0: Not filed
  s1: Request refused
  s2: From your message
  s3: Backlog
  s4: Build state unknown
  s5: Building
  s6: Owner approved
  [*] --> s0
  s0 --> s1: Invalid request
  s0 --> s2: File with quote
  s2 --> s3: Undo
  s2 --> s4: Lose connection
  s2 --> s5: Start work
  s3 --> s6: Approve separately
  s4 --> s2: Confirm not started
  classDef added fill:#246440,color:#fff
  class s1,s2 added
```

TLC: 13 states, 22 steps; Trace, Origin, OwnerOnly, Locked, Parked and NoDeadlock held. Chart hides same-state steps including body edits. One ticket; `valid` abstracts guard and quote validation. This checks the proposal, not identity, disk writes, timing or actual concurrent claims. Formal check recommended during implementation: a successful Undo and a successful claim cannot both consume the same grant. Rerun in throwaway worktree `.pi/design/check`: `~/.agents/skills/statechart/scripts/statechart Request.tla --view view.mjs --out out`.

## Flow

```mermaid
sequenceDiagram
    actor Owner
    participant Chat
    participant Guard as Dotfiles guard
    participant Docket
    participant Store as Local records
    participant UI as Work approvals
    Owner->>Chat: Request a fix
    Chat->>Guard: + File with exact quote
    alt Not the live owner chat in its main checkout
        Guard-->>Chat: Refuse special form
    else Allowed
        Guard->>Docket: + Create with quote
        Docket->>Store: + Validate and record once before exposing Go
        Store-->>UI: + Quote, time and terminal
        alt Undo wins before pickup
            Owner->>UI: Undo
            UI->>Store: Recheck grant and park, retain request
            UI-->>Owner: Moved to Backlog
            Owner->>UI: Approve separately if wanted
            UI->>Store: New owner mark
        else Build starts or state unknown
            UI-->>Owner: Undo locked until safe to act
        end
    end
```

## UI

[All six captures and measurements](report.md). Group puts three active messages above 26 other approvals. Inline keeps all 29 together. Both show the fourth as a Backlog receipt, not a live grant. Empty: omit the section. Loading: use existing panel refresh. Partial: “Build state unknown · Undo locked”. Success: “Moved docket-dnc.37.17 to Backlog.” On stale approval: “Approval changed. Review the ticket before trying again.” Never show a success receipt on failure.

Critique: reduced excess space under short titles and moved status to the right below Undo. The separate group makes the source easier to scan. Inline preserves the existing count. See report for scope and limits.


---

# Your own requests start approved · proposal

When you ask for a fix, the chat you typed into can file it without asking you to approve the same work again. It must quote your message. A forwarded request, a suggestion from another agent or work a build discovers still goes through normal filing.

**One way in, only when creating a ticket:**

```sh
docket new 'Restore the Graph menu' --body "$proposal" --owner-request 'Please fix the Graph menu after switching projects.'
```

Require one nonblank quote and a complete proposal. Limit this to one new work ticket, not an epic that could approve future children. No existing ticket, edit, import, other command or flag can give an agent this power. Ordinary `new` without the flag keeps today’s rules, including inherited approval.

Record the exact quote, filing terminal and time once in local approval history, outside the ticket. Never edit or replace that entry, even after Undo. Changing the title, body or notes cannot change the quote or create approval. Publish the approval only with the matching record. Its source is **from your message**, never your own click.

| Before | What happens | After |
|---|---|---|
| Not filed | Valid request from your chat | Approved from your message. Usual dependencies, design review, holds and build limits still apply. |
| Not filed | Blank quote, invalid session or no Herdr | Refuse the special form. File normally instead. |
| Approved, not started | You choose Undo | Park in Backlog, even under an approved epic. Stop pickup, keep the history and show a receipt. |
| Approved | A build starts or its state is unknown | Lock Undo and say why. Never interrupt a build. Recheck before parking so a stale click cannot undo later approval or a claim. |
| Parked | You approve separately | A new owner approval. The original quote stays in history. |

`docket ready --go --json` uses **`go.by`**: `"go":{"by":"owner_request","at":"2026-12-16T15:42:00Z"}` instead of `"by":"owner"`. This is a source, not another owner role. `pickup` still describes readiness, not authorship. Parked tickets disappear from the list. No keys added or renamed in `ready`, `pull show` or `guard paths` (still eight). Without Herdr, existing records remain readable and normal filing works. Unknown build state still locks Undo.

**What you trust.** Dotfiles must allow this one form only for a live `role=owner-chat` session in its own main checkout (depends on skills `sk-rep`). Refuse coordinators, builds, wrong checkouts and unknown identity. Keep direct Go and owner actions blocked. Docket cannot verify that you typed those words. The guard limits the session, not its honesty. `--owner` is an assertion, not proof. Your checks are the quote in Work approvals and your separate **Approve** on the pull request for its current commit.

**Open choice: give Undo 30 seconds?** Undo is available only until a build starts. For small tickets you may have almost no time to spot a wrong quote. Today a ready notice waits for the next full ticket and Herdr read. If nothing changes, the window checks every 15 seconds. Changes can trigger it sooner, and direct pickup need not wait for a notice. I recommend a visible 30-second wait from filing for these tickets only, enforced at pickup as well as notification. Alternatively keep immediate pickup. The pictures show a full build slot, not a proposed timer.

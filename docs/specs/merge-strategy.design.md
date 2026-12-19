# Design pack: merge strategy

[Spec](merge-strategy.md) · docket-p9m · Drawn at docket `38bc5f45` (work branch `feat/docket-dnc.37.3-split-desk`), skills `7a2d114` (dispatch scripts), dotfiles `c2d4a0a` (merge hook).

**Legend:** + green = added, ~ amber = changed, − = removed. Unmarked parts exist today. Paths start at `crates/` unless qualified. "Close-out" means the dispatch skill's `closeout.py`; "the hook" means the dotfiles Claude Code merge hook.

## Data

No database. Docket keeps these records as files; changes marked.

```mermaid
erDiagram
  DOCKET_TOML ||--o| WORK_BRANCH : "names"
  DOCKET_TOML {
    string prefix
    string work_branch "read from origin default branch"
    string work_branch_epic "+ epic ID"
    string work_branch_until "+ ticket ID or date"
    list release_branches "+ declared, never merged by agents"
    bool records_merge "~ also applies when main is the work branch"
    list advisory_checks
  }
  WORK_BRANCH ||--|| TICKET : "+ ends with epic"
  PULL_REQUEST ||--o{ APPROVAL : "one per approved head"
  PULL_REQUEST }o--o| TICKET : "head branch names it"
  TICKET ||--o{ BLOCKER : "blocked_by, local or foreign"
  PULL_REQUEST ||--|| VERDICT : "docket pull show"
  APPROVAL {
    string pull
    string head "40-hex, file name"
    string at
    string by "owner"
    string source "window"
  }
  TICKET {
    string id
    string status
    string visual "yes or no, read for pictures"
  }
  BLOCKER {
    string id
    string status "open blocks the merge +"
    string repo "foreign: configured root"
  }
  VERDICT {
    int version "1, unchanged"
    string pull
    string head
    bool approved
    string approved_at "~ A's time when carried"
    string reason "+ approval_carried, blocked, release_branch"
    string approved_head "+ only with approval_carried"
    list blockers "+ only with blocked"
  }
```

| Record | Where | Change | Reversible | Backfill |
| --- | --- | --- | --- | --- |
| `docket.toml` | repo, default branch (cached `origin/<default>`) | + `work_branch_epic`, `work_branch_until`, `release_branches` | yes, a records pull request | none: docket's work branch is removed by #416; no repo has another |
| Approval receipt | `<git common dir>/docket/approvals/<owner>/<repo>/<n>/<head>.json` | unchanged; carry is computed, never written | n/a | none |
| Verdict JSON | `docket pull show --json` output | + three reasons, + two optional fields | yes | n/a |
| Sent-back record | docket's data folder, `sent-back/<slug>/<n>/<head>.json` | unchanged; still written for real conflicts | n/a | none |

From: `docket-core/src/config.rs` (`BranchConfig`, `Branches`, `RecordsMerge`), `docket-core/src/pull/receipt.rs` and `receipt/store.rs` (receipts; `pull.rs::Approval` is the legacy window record), `docket-core/src/pull/receipt.rs` (`Verdict`), `docket-cli/src/pull.rs` (`Report`), `docket-core/src/pull/sent_back.rs` (`Record`), `docket-core/src/repository/blockers.rs` (`ForeignBlocker`). `docket.toml` on `origin/main` today names `work_branch = "feat/docket-dnc.37.3-split-desk"`; #416's head drops it.

## State

### Now: a project's branch rules

There is no work-branch lifecycle in code. A checkout resolves to one of three rules on every read.

```mermaid
flowchart TD
  R["Rules::resolve"] --> L{"code_repo link"}
  L -- yes --> WL["WorkBranch, linked: Rule 5 checks and freshness"]
  L -- no --> B{"Repository::branches"}
  B -- "work_branch = default" --> O["Open: any target, any pull request"]
  B -- "work_branch differs" --> W["WorkBranch: recorded pulls into it only, records_merge optional"]
  B -- error --> U["Unresolved: every approval refused"]
```

From: `docket-core/src/pull/rules.rs::Rules::resolve` and `docket-core/src/config.rs::Repository::branches` at `38bc5f45`. `work_branch` comes from the cached default branch's `docket.toml` or the owner's local registration (`repository/store/work_branch.rs`); a mismatch between them is an error. Nothing records an epic or an end, and `docket check` has no branch warning (`docket-core/src/check.rs`: uncommitted, finished-epic, waiting, steering, Go-mark and document warnings only). The finished-epic warning fires at epic close but names no branch.

### Proposed: + an epic work branch's lifecycle

```mermaid
stateDiagram-v2
  classDef added fill:#d4f7d4,stroke:#2a8a2a
  none: None, work lands on main
  unrecorded: Unrecorded, no epic or end
  active: Active
  behind: Behind main 3 days
  ended: Ended
  closing: Closing, pull request into main open
  [*] --> none
  none --> active: owner merges docket.toml with branch, epic, until
  none --> unrecorded: branch named without epic or until
  unrecorded --> active: epic and until recorded
  active --> behind: main commit lacking for 72 h
  behind --> active: coordinator merges main in
  active --> ended: epic or until ticket closes, or date passes
  behind --> ended: epic or until ticket closes, or date passes
  ended --> closing: coordinator opens pull request, drops work_branch keys
  closing --> closing: main moves, coordinator tip merge
  closing --> none: pull request merges
  class unrecorded added
  class active added
  class behind added
  class ended added
  class closing added
```

Every state except None is new (+). From: the spec's lifecycle table. Events and who fires them: "owner merges docket.toml" is a records pull request on main; "main commit lacking for 72 h", "closes" and "date passes" are read by `docket check` from cached refs and ticket status; "coordinator merges main in", "opens pull request" and "tip merge" are coordinator actions; "pull request merges" is the pinned `gh pr merge`. Refused: a second work branch per repo; any event on a declared release branch.

Rules to check: an ended branch warns at every check until its closing pull request merges; a behind branch never blocks a build; no state but None lets the epic's work reach main except the closing pull request; a release branch never enters this machine.

**Not checked with `statechart`.** This draft was written under a brief that allowed writing only the spec and this pack, so the model was not run. Before approval, run `scripts/statechart` from the statechart skill on a model with one work branch, main moving and the epic closing, with the four rules above as invariants, and put its `chart.mmd` here in place of the hand-drawn diagram.

### Now and proposed: the merge verdict

```mermaid
flowchart TD
  S["docket pull show URL"] --> P{"open, readable, recorded, on target, linked Rule 5"}
  P -- no --> X["refused: that reason"]
  P -- yes --> RB{"+ target is a release branch"}
  RB -- yes --> REL["+ release_branch, not approved"]
  RB -- no --> A{"Approve at this head"}
  A -- yes --> BL{"+ ticket has an open blocker"}
  A -- no --> C{"+ Approve at an earlier head, every commit since a clean tip merge, no visual overlap"}
  C -- yes --> BL
  C -- no --> T{"merge-types rules"}
  T -- "type_personal or type_prototyping" --> BL
  T -- no --> RO{"records only"}
  RO -- yes --> ROK["records_only"]
  RO -- no --> MS["missing or stale"]
  BL -- yes --> BLK["+ blocked, not approved, blockers listed"]
  BL -- no --> OK["owner_approved, + approval_carried, or type reason"]
  classDef added fill:#d4f7d4,stroke:#2a8a2a
  classDef changed fill:#ffe9b3,stroke:#b07a00
  class RB,REL,C,BL,BLK added
  class OK changed
```

Now, from `docket-core/src/pull/receipt/store.rs::merge_verdict` (owner approval at head, then `allows_records`) and `docket-cli/src/pull.rs::lookup` at `38bc5f45`: only `owner_approved` and `records_only` approve. The type branch is skills' merge-types spec (docket-bzn, docket-sux), not built yet. The hook accepts exactly `owner_approved` and `records_only` and checks the key set, so it refuses the new reasons until it learns them.

Clean tip merge, the carry test for each commit on H's first-parent chain back to A: two parents; first parent is the previous commit; second parent on the base's first-parent line (cached ref); tree equals git's default three-way merge of the parents, with no conflict and no locally configured merge driver. Visual overlap: the ticket is visual and the merge changed a path the pull request changes.

Formal check: recommended. Property: a head reads `approval_carried` only if its tree equals the clean merge of an owner-approved head with base commits, at every step of its chain.

### Now and proposed: a pull request row on the Pull requests screen

```mermaid
stateDiagram-v2
  classDef added fill:#d4f7d4,stroke:#2a8a2a
  Mergeable --> Approved: Approve
  Pending --> Approved: Approve
  Draft --> Approved: Approve
  Failing --> SentBack: Send back
  Conflicts --> SentBack: Send back
  MissingEvidence --> SentBack: Send back
  SentBack --> SentBack: Retry
  Release: Release, managed on GitHub
  class Release added
```

From: `docket-window/src/pulls/decision.rs` `machine!` at `38bc5f45` (states Checking, OtherTarget, Unrecorded and Stacked have no transitions and are omitted; every other pair is a refusal). Proposed: + `Release` refuses Approve, Send back and Retry. A carried approval is not a new state: the row derives Approved from the verdict's carry instead of only a receipt at the current head (`pulls/refresh.rs::approved`). An open blocker is a detail line, not a state: Approve stays available.

## Flows

### Main moves; the merge is clean; approval carries

```mermaid
sequenceDiagram
  actor Owner
  participant W as Window
  participant C as Coordinator
  participant X as Close-out
  participant G as GitHub
  participant D as docket pull show
  participant H as Merge hook
  Owner->>W: Approve at A
  Note over G: a sibling merges, the pull request reads Conflicts
  C->>X: + tip merge for the ticket
  X->>X: git merge --no-ff origin/main, no edits
  X->>X: gate at H
  X->>G: push H
  W->>D: refresh
  D-->>W: + approval_carried from A, row Approved
  C->>H: gh pr merge N --merge --match-head-commit H
  H->>D: docket pull show URL --json
  D->>D: + chain H to A is clean tip merges, no visual overlap
  D->>D: + ticket blockers all closed
  D-->>H: approved true, approval_carried, approved_head A
  H-->>C: allowed
  C->>G: merge commit into main
```

Lifecycle event: none (main stays None). Failure path: git stops on a conflict or the gate fails at H; close-out aborts, leaves A as the head and the coordinator sends a round to the build. The new head after the fix reads `stale` and the owner approves again.

### Only behind: merges as is

```mermaid
sequenceDiagram
  participant C as Coordinator
  participant H as Merge hook
  participant D as docket pull show
  participant G as GitHub
  Note over G: main moved, no conflict
  C->>H: gh pr merge N --merge --match-head-commit A
  H->>D: docket pull show URL --json
  D-->>H: owner_approved at A
  C->>G: merge commit brings main and A together
```

Unchanged for unlinked projects (`allows_freshness` passes them). ~ The coordinator no longer merges the tip into an approved pull request that is only behind. Linked projects keep Rule 5: they still need the tip, and the carry flow above keeps their approval.

### Merge order across repos

```mermaid
sequenceDiagram
  participant C as Docket coordinator
  participant T as Tickets
  participant D as docket pull show
  participant S as Skills coordinator
  C->>T: docket dep add docket-nwi.13 sk-vk9
  C->>D: (hook) pull show for nwi.13's pull request
  D->>T: + nwi.13 blocked_by sk-vk9 (foreign, open)
  D-->>C: + approved false, blocked, blockers sk-vk9
  S->>S: sk-vk9 merges, ticket closes on skills main
  C->>D: pull show again
  D->>T: sk-vk9 closed
  D-->>C: owner_approved
```

Replaces the hold "Merge only after skills sk-vk9 lands". Failure path: skills is not a configured repo on this machine or its checkout is unreadable; the verdict reads `unavailable` and refuses.

### An epic branch ends

```mermaid
sequenceDiagram
  actor Owner
  participant K as docket check
  participant C as Coordinator
  participant G as GitHub
  Owner->>K: closes the epic (Close in the window)
  C->>K: docket check at wake
  K-->>C: + work branch epic/docket-abc ended: open the pull request into main today
  C->>G: pull request into main, drops work_branch keys
  K-->>C: + warning names the pull request until it merges
  Owner->>G: Approve in the window, coordinator merges
  Note over K: lifecycle none: builds target main
```

Lifecycle events: epic closes → Ended; opens pull request → Closing; pull request merges → None. The "3 days behind" warning follows the same path with "coordinator merges main in" as the fix.

### Migration: docket returns to main

```mermaid
sequenceDiagram
  actor Owner
  participant C as Coordinator
  participant G as GitHub
  participant T as Tickets
  Owner->>G: Approve #416 (merges the old work branch, drops work_branch)
  C->>G: merge #416 with a merge commit
  C->>C: main and install checkouts to main
  C->>G: retarget #415 and #399 to main (heads unchanged)
  C->>T: nwi.13 blocked_by sk-vk9, nwi.14 blocked_by nwi.13, release both holds
  C->>C: tell running builds to merge main
```

Every lifecycle event and new verdict reason in the spec appears above, except `release_branch`, which has no flow: it refuses before any approval is read.

## UI

Pictures come in a design round before build, for each visible change below. No mockups in this pack.

### Pull requests rows

Changed: the status word and detail line on each row (`pulls/view.rs::combined_pull_card`, `pulls/approval.rs::earlier_label`).

| State | Status | Detail line |
| --- | --- | --- |
| Approved at this head | unchanged "Approved" | unchanged |
| Approval carried | ~ "Approved" (was "Approved at an earlier version · 1 new commit" with Approve shown again) | + "Carried over a clean merge of main · approved at abc1234" |
| Approved, open blocker | unchanged "Approved" | + "Merges after docket-xyz (open)" |
| Not approved, open blocker | unchanged "Ready" | + "Merges after docket-xyz (open) · skills sk-vk9 (open)" |
| Blocker unreadable | unchanged | + "Merge order unknown: cannot read skills. Check the project list." |
| Conflicts | unchanged "Conflicts" | + "Coordinator is merging main" while a tip merge runs (from the build record, if the builder can read it; else unchanged) |
| Visual overlap after a tip merge | ~ "Not ready: design evidence" | + "Main changed this change's files; pictures are being retaken" |
| Release branch | + "Managed on GitHub" | + "Release branch: you merge this on GitHub" |
| Empty, loading, error | unchanged | unchanged |

### Not visible

`docket check` warnings and `docket pull show` text and JSON change CLI output, not a page. Warning copy, within spec decision 4:

- "work branch epic/docket-abc-slug ended (docket-abc closed): open the pull request into main today"
- "work branch epic/docket-abc-slug is 3 days behind main: merge main into it"
- "work branch feat/x has no epic and end condition: set work_branch_epic and work_branch_until in docket.toml"
- "work branch epic/docket-abc-slug ended: pull request #N into main is open"

ux-critique: not run; there are no mockups yet. It runs on the design round's pictures.

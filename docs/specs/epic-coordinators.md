# One coordinator per initiative

Ticket: docket-8i6. Round 1 answers: docket-q-a99109119b6491df (owner accepted all nine recommendations, 2026-12-17).

## Goal

A project can run several coordinators at once: one per initiative (top-level epic) plus the repo coordinator, each receiving only the notices for its own work, with merges into the shared integration branch still made by one coordinator in one queue.

## Why

The owner, 2026-12-17: "another feature we need, especially as projects mature, is to be able to host multiple coordinators, each based around a single initiative/epic, that way we can avoid churn between cross-epic collisions". Today one coordinator per repo receives every notice for every epic: a build report for one epic waits behind a merge, a re-gate or a Mac run for another, and the owner reads one long interleaved stream. Success: each initiative's coordinator sees and acts on its own epic's work promptly, and the owner can focus the coordinator for the initiative he cares about.

## Non-goals

- Separate integration branches per epic (decision 3).
- Per-epic build limits (decision 7).
- Removing file collisions between epics. Builds of different epics still meet at the shared integration branch; the merge queue (decision 4) keeps that orderly, it does not prevent it.
- Automatic coordinator starts (decision 6).
- A chat session per epic (decision 5).
- Anti-goal: any notice that reaches no coordinator, or reaches two that both act on it. Either is a failure even if everything else works.

## Decisions

1. (user) An initiative is a top-level epic: an epic with no parent. Its child epics and tickets belong to its coordinator. A ticket with no top-level epic belongs to the repo coordinator.
2. (user) The repo coordinator remains. It owns unparented tickets, records pull requests, and receives any notice that no live epic coordinator covers.
3. (user) One shared integration branch. All builds branch from and merge into it; the owner's installed window is built from it.
4. (user) Only the repo coordinator merges, re-gates combinations, installs and relaunches the window, in one queue. Epic coordinators launch builds, answer their questions, review reports, publish pull requests, and retire their own builds after the merge.
5. (user) One chat session per repo (docket-tc8). Focus on an initiative's coordinator line goes to that initiative's coordinator.
6. (user) The owner starts an initiative's coordinator from that epic (the same Start as a project, scoped to the epic). It ends when the epic closes, after its README pass. Nothing starts automatically.
7. (user) No per-epic build limit. The global and per-repo limits apply across all of a repo's coordinators; whoever launches first takes the slot.
8. (user) One spec across docket, skills and dotfiles, with tickets per repo; docket first.
9. (agent call) Labels. An initiative coordinator carries `role=coordinator` and `scope=<epic id>` in the main checkout. The repo coordinator carries `role=coordinator` with no `scope`. At most one live coordinator per scope per checkout; two for one scope is a conflict for that scope only, shown as today's conflict, and its notices fall back to the repo coordinator with a warning.
10. (agent call) Routing. A notice about a ticket goes to the coordinator of the ticket's top-level epic at the time of the notice if one is live and reachable; otherwise to the repo coordinator; otherwise to the global coordinator as today. Notices with no ticket go to the repo coordinator.

    | Notice | Goes to |
    | --- | --- |
    | ready, needs your decision, question answered, step done, build report reminders | the ticket's initiative coordinator, else repo |
    | pull request Approved | the repo coordinator (it merges) and, as information, the initiative coordinator |
    | pull request sent back, advisory check failed | the initiative coordinator (it fixes), else repo |
    | pull request merged | the initiative coordinator (it retires), else repo; never the coordinator that merged (docket-dgp rule) |
    | anything not about a ticket | the repo coordinator |

11. (agent call) Moving a ticket to another epic changes where its later notices go. A build already running stays with the coordinator that launched it until it is retired: holds and claims keep their `by` address, and a notice for a ticket held by a live coordinator goes to that holder.
12. (agent call) Queue scope. `docket ready --go --json` gains `--scope <epic id>` and `--scope repo`; repo scope is every approved ticket not under a live initiative coordinator. The stop hooks and `go-state.py` read the scope from the session's own labels, so a coordinator is held responsible only for its own queue. Unscoped output is unchanged.
13. (agent call) The repo coordinator's merge queue. An initiative coordinator hands over an approved pull request with a docket note or message naming it; the repo coordinator verifies Approve, gates the combination of everything waiting, re-gates, merges, installs, relaunches and tells each owning coordinator the new tip. Order is first approved, first merged.
14. (agent call) Shared main checkout. All coordinators write ticket and build records in the one main checkout. Ticket writes are already locked by docket. The skills close-out and launch scripts take one repo-wide lock around their Git operations in the main checkout, so two coordinators never hold the Git index at once.
15. (agent call) Window. The coordinator line follows the selection: an initiative selected in the project picker or board shows its coordinator (Focus, Start, Resume, Ended as today); otherwise the repo coordinator. Work approvals and the board show which coordinator covers each initiative. Exact look is a design round with pictures before building.
16. (agent call) Orient reports each repo's coordinators by scope, and an initiative with approved work but no coordinator as covered by the repo coordinator.
17. (agent call) Guards. The merge guard in dotfiles refuses `gh pr merge` from a session labelled with a `scope`. Every other guard is unchanged.

Round 2 (docket-q-80936a1d4e9701e6, owner accepted all six recommendations):

18. (user) Undelivered notices. When no coordinator can receive a notice (initiative, repo and global all ended or unreachable), it is kept as pending work that survives a restart of the window and is delivered once, to the next coordinator that becomes reachable under the routing of decision 10. Meanwhile the window shows a visible undelivered receipt. This replaces "nothing is ever routed to no one" with "nothing is ever dropped".
19. (user) Takeover. When an initiative's coordinator is gone, the repo coordinator retires that initiative's merged builds itself, without sending itself a notice, and does the epic's README pass if the epic closes before the owner resumes its coordinator. A resumed initiative coordinator takes over only what is still open.
20. (user) Combined failure. When approved pull requests pass alone but fail together, the merge queue rechecks them in approval order against the current base, merges each one that passes, and sends the first one that breaks back to its initiative's coordinator. A reviewed head is never changed to make it pass.
21. (user) One initiative per build. A build launched by an initiative's coordinator holds tickets from that initiative only; the launcher refuses others. Work that spans initiatives belongs to the repo coordinator.
22. (user) Direct answers. An answer to a question asked by a build that is still running goes straight to that build, as today. The initiative routing applies only when the asker is gone.
23. (user) Global merges. The global coordinator may still merge approved pull requests for a repo that has no coordinator of its own (`docket.md` decision 43). In a repo with a repo coordinator, only the repo coordinator merges; coordinators scoped to an initiative never do.

### Initiative coordinator lifecycle

| State | Event | Next | Effect |
| --- | --- | --- | --- |
| none | owner Start on the epic | starting | launcher labels `role=coordinator`, `scope=<epic>` |
| starting | launch confirmed | live | notices for the epic route here |
| starting | launch failed | none | the reason is shown; notices stay with the repo coordinator |
| live | terminal ended | ended | notices fall back to the repo coordinator |
| ended | owner Resume | starting | as Start, resuming the ended session |
| live | epic closed and README pass done | retiring | coordinator hands any open pull request to the repo coordinator |
| retiring | session exits | none | |
| live | second coordinator labelled for the same scope | conflict | notices for the scope go to the repo coordinator, with a warning |
| conflict | one of the two loses the label or ends | live | |

Rules: a live initiative coordinator never merges, installs or relaunches; it is never sent another initiative's notices; no notice is ever dropped (decision 18); an ended coordinator's merged builds are retired by the repo coordinator (decision 19).

### Merge queue

| State | Event | Next |
| --- | --- | --- |
| approved | handed to the repo coordinator | queued |
| queued | combination gate and re-gate pass | merging |
| queued | a gate fails | sent back to the initiative coordinator |
| queued | passes alone, fails combined | recheck in approval order; merge each passing one; send the first breaking one back (decision 20) |
| merging | merged | merged; owning coordinator told the new tip and retires, or the repo coordinator retires it if that coordinator is gone (decision 19) |

## Builder check

See the [design pack](epic-coordinators.design.md) for current behavior, proposed flows and cases that still need a decision. The following clarify the numbered decisions, not the owner’s approval records.

- (agent call) **Scope is part of identity, not a new role.** Apply decision 9 to live lookup, conflicts, launch, Focus, finished history and Resume. Match checkout and scope before choosing the latest ended terminal. Keep today’s recovery checks (including exits 129 and 143). A missing scope means repo, not a wildcard. A malformed scope never grants repo authority. Keep parking, watch-only contacts, global role exclusions and the All projects line from `docket.md` decision 43. At adoption update its repo cardinality and remove the old initiative non-goal.
- (agent call) **Coverage is not merge authority where a repo coordinator exists.** Per decision 23, Global keeps the covered-repo merge exception of `docket.md` decision 43 only for a repo with no repo coordinator. In a repo with a repo coordinator (live or ended), an approved pull waits for it, and Global reports the gap instead of merging. Refusing a `scope` label alone does not enforce this: Global has no such label. Update `dispatch/global.md` and test the global instructions separately from the scoped shell refusal in decision 17.
- (agent call) **A move changes future work, not an existing build.** In the lifecycle rule, “another initiative’s notices” excludes the original coordinator’s own outstanding build (11). Use the actual holder for a build notice, not for merge authority. `Hold.by` is the creating terminal, not proof of its role. Verify it against Herdr. A primary claim is `in_progress`, with no `by` field. Use the matching active build’s `loop.md` (`Tickets`, `Coordinator`, `Terminal`) for that association, not `go.by` or a new ticket field. Verify the build identity before trusting a reused address. After retirement use current ancestry.
- (agent call) **One actionable destination.** The Approved copy is informational. Deduplicate handover and approval by canonical pull URL and approved head. The repo coordinator can enqueue its own work without a second sender. Use the existing approval time (`Approval.at`), not message arrival, for order, breaking ties by URL. Recheck the exact approved head and current integration base before merging. A changed head stops that entry until fresh Approve. A changed base needs fresh gates, not a substituted head. A queue failure is a request for repair, not a new owner Send back decision.
- (agent call) **Partition work, not capacity.** Resolve the top-level epic through parents, including the epic itself. Use one snapshot for scope and coverage. Never count room separately per scope. Keep unscoped output and pickup ordering unchanged. Apply the same ownership test to ready batches, retries, `stalled` rows and summary counts, including reports, holds and finished epics. `go-state.py` normally consumes the stalled board, and `stalled-go.py` also reads it directly. Filtering only `ready --go` misses both. Check scope in the hooks’ identity test before treating two terminals in the same checkout as duplicates.
- (agent call) **Check again at the point of action.** Before launch, serialize the last scope, pickup and shared capacity check through registration of the live build. Reading capacity before taking a Git lock cannot reserve a slot. Keep the main index lock separate from long gates and owner waits. Test simultaneous starts for one remaining slot as well as publish against retire. On delivery, recheck the destination and split mixed batches. An uncertain paste is not a refusal: do not send a second actionable copy to a fallback.

## Acceptance checks

- With a fake Herdr holding a repo coordinator and two initiative coordinators: a ready notice for a ticket in initiative A reaches only A's coordinator; one for an unparented ticket reaches only the repo coordinator; with A's coordinator ended, A's notice reaches the repo coordinator. Baseline: today every one of these reaches the single repo coordinator.
- Moving a ticket from A to B: its next ready notice goes to B; a build already held by A's coordinator keeps going to A until retired.
- `docket ready --go --json --scope A` lists only A's approved work; `--scope repo` lists the rest; unscoped output is byte-identical to today's.
- From a scoped session, `gh pr merge` is refused by the guard; from the repo coordinator it is allowed as today.
- Two coordinators retiring and publishing at once in the same main checkout never fail on a Git index lock.
- With every coordinator ended, a ready notice shows as undelivered, survives a window restart, and reaches the first coordinator started afterwards exactly once.
- With A's coordinator ended, a merged pull request of A is retired by the repo coordinator, and the repo coordinator receives no notice of its own merge.
- Two approved pull requests that pass alone and fail together: the earlier one merges and the later one goes back to its initiative's coordinator, with neither head changed.
- Launching one build for tickets in two initiatives from an initiative coordinator is refused.
- An answer to a question from a running build reaches that build directly, as today.
- Outside the code: the owner starts a coordinator for one real initiative, approves work under it and under another epic, and sees each report arrive at the right coordinator, and the merge done by the repo coordinator.

## Verification plan

- Docket: CLI tests with a fake `hc` for labels, routing, scope and fallback (the existing coordinator and notice test seams); window rendered tests for the coordinator line after the design round.
- Skills: script tests for `go-state.py` scope, the stop hooks, the launch and close-out lock, and the launcher's `--scope`.
- Dotfiles: guard tests for a scoped session's merge.
- One owner trial on this machine as the last check.

## Ask-first boundaries

- Any change to the single integration branch, or to who may merge.
- Any per-epic limit, automatic start, or chat session per epic.
- Any change to how approvals or pull request Approve are recorded.
- A window change beyond the coordinator line and the per-initiative indication, or any look not picked in the design round.

## Left to the builder

- The exact label value format and how the launcher passes the scope.
- How the handover to the merge queue is recorded (note or message), within decision 13.
- Lock mechanism and timeout for decision 14.
- Wording of warnings and fallbacks.

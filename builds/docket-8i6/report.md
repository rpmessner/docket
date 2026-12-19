# docket-8i6 · Spec review and design pack

Ready for the owner’s question round, not yet for implementation. No product changes or commits. Both files are untracked in the main checkout.

- [Spec](../../docs/specs/epic-coordinators.md#builder-check): six marked agent calls. Removing the inserted section restores the original SHA-256 `babeb76400c3d72fb6388e6b8c12ea9a9928d1342c7bc87dac53ac80d35a0e55`. No owner decision changed.
- [Pack](../../docs/specs/epic-coordinators.design.md): Data skips the table diagram and inventories labels, records and locks. State compares the current link and approval actions with the proposed lifecycle, queue, routing and shared critical section. Flows trace ready, Approved through retirement, a move and an ended coordinator. UI gives example line and coverage copy for each state. Pictures and rendered critique belong to the later design round.

## Owner questions, ranked

1. **When every destination is unavailable, what counts as delivery?** With no automatic starts, “nothing is ever routed to no one” cannot hold literally. Is a visible undelivered receipt sufficient, or must outstanding notices survive a restart and replay to the next eligible coordinator? Recommend durable pending work with deduplication and explicit reconciliation for uncertain sends. This determines storage and retry scope across notice types.
2. **Who takes over unfinished work if its coordinator disappears?** If Repo merges while A is absent (or for its own ticket), “else repo” and “never the coordinator that merged” conflict. Recommend Repo takes responsibility for retirement in its queue without a self-notice. Use the same takeover for an ended coordinator’s outstanding builds and README pass if the epic closes before Resume. Confirm whether this takeover sticks if A resumes. This affects the handover record, resume behavior and when cleanup is safe.
3. **What should fail when two approved pulls pass alone but fail together?** Returning both versus merging the earliest passing prefix changes FIFO progress and who gets a repair request. Recommend recheck the earliest prefix against the current base, merge only passing items in order and return the first breaking addition to its publisher. Never change a reviewed head to make it pass.
4. **Can one new build or pull span multiple initiatives?** `launch.py` accepts several ticket IDs. `pulls.rs::ticket_hint` can be ambiguous, and a single publisher must retire the build. Recommend one initiative per new scoped build, with truly cross-initiative work owned by Repo. This affects launch validation and routing for repair, approval information and retirement.
5. **Does a live original asker still get its answer directly?** `question/delivery.rs::answer_result` tries that terminal before a coordinator. Decision 10 names the initiative coordinator. Recommend keep direct delivery, applying the scoped rule to the fallback pointer only. Replacing direct delivery changes who sees private text and whether a waiting builder can continue.

## Evidence

Cold builder read in this session, Rust and Python. No children, terminals, window or browser. Source baseline `b483e028a0ab0fcb42914678980eda34363110e5`. Checked `docket show docket-8i6` and `docket ready --go --json` in main. Companion scripts: skills `4ec5b6c`, hooks `6cba836`.

Answered by code or decisions: claim status has no `by` (use verified active loop identity), move exception applies to existing builds, global coverage is not merge authority under decision 4, and the stop hooks consume stalled data directly. Minor calls: scoped history lookup, approval time and tie break, handover deduplication, fresh checks before action, and separation of Git and launch critical sections.

Statechart/TLC rerun in `/tmp/docket-8i6.PWASTH/verify-{Life,Queue,Shared,Routes}`. Inputs and rerun command in the pack’s State section. Counts are states/steps:

- Life 6/9, exit 0: fallback and no deadlock.
- Queue 16/23, exit 0: FIFO, serial merge, Repo only, owner told, no deadlock. Second item may be handed over first.
- Shared 108/192, exit 0: exclusive writer, one slot, privileged actions only by Repo, partition, no deadlock. Assumes shared admission through registration.
- Routes 9/13, exit 1: three counterexamples. Hold → MoveHeld violates literal current-epic isolation, clarified by decision 11. LoseA → Merged violates NeverMerger. LoseA → LoseRepo → LoseGlobal violates Delivered. Last two remain open above. HeldStays, Ready, SingleActor and NoDeadlock hold for a single routing decision, not crash recovery.

## Review notes

**Standards.** No outstanding document defects found. The branch is exactly the requested base, so `git diff b483e028a0ab0fcb42914678980eda34363110e5...HEAD --stat` and the commit range are empty by design. Reviewed the requested untracked files directly and checked the original spec hash. No code or protected config changed.

**Spec.** Important clarification added: `docket.md` decision 43 and `dispatch/global.md` currently allow Global to merge for covered repos. Decision 4 requires changing that policy. The scoped guard alone cannot stop Global. Update the old non-goal and cardinality on adoption. The ranked questions above are open product choices, not changes made to the owner’s decisions.

**Risk.** Important gaps documented: `coordinator.py::holder_role` treats checkout peers as conflicts, `go-state.py` prefers the stalled board, and `stalled-go.py` also queries it directly. Filtering only ready output would leave duplicate or missing work. `capacity.rs::slot_waits` ranks before launch and `launch.py::start` reads capacity before locking. With one slot, B can be excluded before racing A. Decision 7 requires scoped eligibility plus atomic shared admission, preserving the unscoped contract. Today’s merged receipt infers the merger from the holder, which fails once publisher and merger differ. These are build risks, not verified implementation behavior.

## Final checks

- Compared both Now charts against expanded Rust transition rows (16 link edges, 7 pull edges), all four proposed charts against fresh generated states and arrows, and all four sequences for declared participants and balanced branches. Matched. `mmdc` not installed. Reviewed syntax manually, no Mermaid CLI parse or rendering claim.
- `docket check` in main: exit 0, `valid: true`, `errors: []`, 84 warnings (82 uncommitted tickets and existing stale claims `docket-lqi.14`, `docket-lqi.24`). Full output `/tmp/docket-8i6.PWASTH/final-check.json`.
- No Rust gate or live trial for this docs-only brief. Next: coordinator brings the ranked questions to the owner before spec approval. No ticket status changes.

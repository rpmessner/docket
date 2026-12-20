# docket-p9m.19: approved collision spec and proposed tickets

Planning only. The owner accepted the spec in `docket-q-18b3fc71b94b6f2b`. This build did not change product code, ticket status, merge policy, or UI, and filed no tickets.

## Changed

- `docs/specs/collision.md`: checks same-repo, same-target paths before a slot grant and again at launch. Waiting for a collision uses no slot. A stopped build still holds unpublished paths, and an open PR holds its changed paths through settlement. The existing merge verdict stays in charge of which PR can merge.
- `docs/specs/collision.design.md`: current and proposed data, lifecycle and flow views. No page change.
- `notes/2026-12-20-research-collision-history.md`: pinned Git tips, counting method, file and area counts, and the ten incident tickets linked to their PRs. The coordinator confirmed this path because docket's document layout does not allow `docs/research/<slug>.md`.

## Evidence

The fallback to local Git was necessary because `gh auth status` had no login. The sample contains 29 docket conflict send-backs, 21 skills conflict send-backs, and none in dotfiles. Git reproduced 49 of 50 from the recorded heads and inferred base tips. In docket, window files appear in 17 records, then the late burst shifts to the pull verdict: #423 and #429 both conflict on the CLI pull command and receipt store. In skills, 17 records include Dispatch; `closeout.md` appears in 7 and `launch.py` in 4. The builder worker appears once. Dotfiles' hooks changed in 62 of 141 landed PRs but have no recorded conflict. The original docket cut reproduces 26 conflict records against 403 landed PRs. The 68% tip-merge baseline measures more than conflicts.

The replay verifies the file attribution, not prediction accuracy before a build starts. Missing evidence includes undeclared original scope, pairs that could have started, and conflicts fixed without a send-back. The research recommends a record-only week to measure that gap instead of blocking broad areas or splitting files immediately.

Checks:

- `python3 /tmp/docket-p9m.19-replay.py`: replayed the recorded heads, asserted that every reproduced conflict path was shared, and checked the pinned merge counts. The note has the reproducible command sequence.
- `statechart` on `/tmp/docket-p9m.19-model/Collision.tla`: 216 states / 1,050 steps for same-path jobs, 288 / 1,536 for disjoint jobs. Both runs reported all listed rules hold. The revised pack matches the same-path generated chart and distinguishes launch in flight from the existing idle-turn `Starting` state. This is model proof, not a test of a product gate or launcher.
- Local Markdown links resolve. `git diff --check 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc...HEAD` passed. `docket check` in the main checkout and the worktree's commit hook returned `valid: true`, no errors, and existing ticket/work-branch warnings.

## Review notes

- **Standards:** No open Important or Critical findings. The draft declares the grant/launch state transitions and leaves side effects to the adapter. The docs use the tracked spec, pack, and note layout. No renderer was installed for a separate Mermaid CLI check; the main proposed chart comes directly from `statechart`.
- **Spec:** No open Important or Critical findings in the draft against the brief. Fixed an ambiguous path declaration and covered the named late-burst cohort rather than relying on path frequency. Kept records-only paths in scope because two docket replays include them. Unable to establish the true prior GitHub target for docket #160; the inferred replay was clean and the observed record still counts.
- **Risk:** No open Important or Critical findings in the docs diff. The load-bearing design rule is one locked collision decision and claim per grant, with no release gap at PR handoff. The bounded model checks overlapping active grants and loss of a prior claim. Actual cache freshness, concurrent redemption, failed launcher recovery, and wait-history compatibility still need product tests after approval.

## Owner decisions

The owner answered "yes: all three as recommended" in `docket-q-08be76df02848ce2`. Decisions 3, 5, and 7 of `docs/specs/collision.md` record the answers: exact overlap waits, existing overlaps may finish in turn, and one score-only week precedes the enforcement review. The approved spec path is `~/dev/utils/collide/docs/specs/collision.md`. There is no preview or browser check for this docs-only build.

## Proposed ticket breakdown

Use docket-p9m.19 as the parent epic in Docket after the owner approves this breakdown. These letters are proposal labels, not tracker IDs. File the Dispatch ticket in **skills** under a linked local parent as needed; use a real cross-repo blocker for its Docket dependency. **Dotfiles** is a pilot and enforcement project, not a code-change repo for this spec. It consumes the same coordinator admission flow and needs no new hook or ticket of its own. None of the slices adds a window or changes merge approval. If a slice needs new user-visible copy or layout, stop for the ticket-level design round.

### A. Record the collision verdict without changing grants · docket

**Blocked by:** none after the approved spec lands. **First runnable slice:** turn on scoring for a fixture project, queue two same-path jobs and one disjoint job, and inspect recorded verdicts against the grants that still follow today's rank.

- **What it delivers:** Read optional Touches paths, resolve the repo/target, and assemble a complete or unknown footprint for in-flight builds and pinned open PRs. Score before rank with no behavioral change. Use the current wait history for local observations, with no branch fetch under the machine lock.
- **Interfaces:** Produces `CollisionInput` (job kind, intent and pre-round scope, repo and target, input versions, active and inactive claims, completeness) and `CollisionVerdict` (clear, exact blockers, unknown footprint, unavailable roster; optional area notes). Emits `CollisionObservation` (time, input versions, job, outcome, identities, paths). B uses the same pure verdict. E joins observations to grants and landed PRs.
- **Acceptance:** [ ] A #423/#429-style candidate reports the CLI or receipt-store overlap against #425; a candidate on a different repo or target stays clear. [ ] Cover literal intent, case, rename endpoints, deleted and record paths, dirty worktrees, unlinked drafts, own-PR exclusion, unknown footprint versus missing roster, and a newer observed PR head invalidating cached data. [ ] Verify stopped-to-PR union and handoff, merge visible in the launch target, close/discard, and retarget handling. [ ] Check the pre-existing finishing allowance only suppresses an inactive sibling's known same-path blocker; newly added paths and unknown input still score. [ ] Legacy history still reads and the fixture's actual grants do not change.
- **Pack slice:** Data `FOOTPRINT_VIEW` and `ADMISSION_DETAIL`, and the first flow through `Read with overlap`. Spec decisions 1, 2, 3, 4, 5, and 7 as observations only.

### B. Reserve exact paths when granting a slot · docket

**Blocked by:** A. **Demo:** enable enforcement in an isolated fixture. Two concurrent reads request a slot for overlapping jobs; one gets it, while a disjoint job can use another slot.

- **What it delivers:** Use the verdict in both rank passes, add a path claim to the grant under the existing lock, and carry it through launch, stop, and PR handoff. The coordinator diagnostic names blockers without mutating tickets. Support one redemption and safe recovery; keep enforcement off in real projects until F.
- **Interfaces:** Consumes A's `CollisionVerdict` and pinned inputs. Produces `AdmissionGrant` (ticket, job, target/tip, grant identity and expiry), `RedeemGrant` (same identity, updated inputs), and a result of launch identity or a reason to wait. Produces recorded launch/release facts for C and D and a local mode setting for F. Use the same predicate at grant and redeem.
- **Acceptance:** [ ] An exact or unknown blocker uses no capacity or guarantee, and the next disjoint candidate can run. [ ] Two readers or two redeemers cannot win the same claim. [ ] A changed path, target, or unreadable roster revokes an unused grant without a lapse penalty; unused timeout keeps the existing penalty. [ ] Uncertain launch keeps the claim; definite failed launch releases only the unused claim. An observed idle turn keeps the existing `Starting` reservation. [ ] An inactive overlapping pair can finish one at a time, never using the exception for new work, a newly overlapping path, or an unknown claim. [ ] Stop frees the slot, not unpublished edits; PR handoff has no admission gap. Misses and ungranted starts are counted, not preempted. Merge verdict tests stay unchanged.
- **Pack slice:** `Waiting → Granted → Launch in flight → Starting / Running / Stopped`. Stale grants return to Waiting. Stopped claims transfer to the PR or release on confirmed settlement.

### C. Start Dispatch work only after redeeming its grant · skills

**Blocked by:** B's usable grant/redeem contract. **Demo:** with a fake Docket and Herdr, try one normal start and one round against the same grant. Only the matching redemption launches.

- **What it delivers:** Put new, `--self`, design and finishing starts through the same current-grant path. A refusal leaves the job waiting; an interrupted launch reconciles the same identity rather than spawning again. Preserve existing launches in record-only mode.
- **Interfaces:** Consumes B's `AdmissionGrant` and `RedeemGrant` result. Produces confirmed spawn, definite failure, or unresolved launch evidence keyed by the launch identity; B consumes that outcome and D tests the boundary. Use the checked target tip and the normal approved/pinned merge policy.
- **Acceptance:** [ ] Wrong job, lapsed grant, changed target, and newly overlapping PR refuse before spawning in enforcement mode. [ ] A race or retry cannot create two turns for one redemption, including `--self` and fixes sent into a live terminal. [ ] Interruption before or after launch has an end-to-end test that keeps an ambiguous claim and eventually accounts for one start. [ ] Score-only behavior and unmodified approval checks pass their existing tests.
- **Pack slice:** The coordinator/launcher, Capacity, and Herdr steps in “Redeem, start, and keep the claim until handoff.”

### D. Keep the grant and handoff invariants checked against the build · docket

**Blocked by:** B and C. **Demo:** run the formal-to-code check against two capacity readers and an interrupted launch fixture.

- **What it delivers:** Owner starts `create-formal-verification-skill` for the pack's recommended property. Keep a repo-local check of the declared lifecycle and the actual admission/launch seam. No new UI or merge policy.
- **Interfaces:** Consumes B's state table and C's identity and outcome facts. Supplies the verification result required by F.
- **Acceptance:** [ ] Concurrent reads cannot issue two active same-target grants for the same path. [ ] Stopped-to-PR handoff does not open an admission gap. [ ] A competing launcher and an interrupted launch preserve one redemption; a stale unused grant does not start. [ ] The check fails on a mutation that skips the claim or drops it before handoff.
- **Pack slice:** Proposed state chart plus the stated formal property and omitted crash/recovery case.

### E. Score collisions for one week without blocking builds · docket, operating docket, skills, and dotfiles

**Blocked by:** A deployed for the three pilot projects. B, C, and D do not block the score-only week. **Demo:** read a seven-day report with one row per project and the original grants still in effect.

- **What it delivers:** Run a full week with one scoring rule version, unchanged grants and a recorded merge-policy baseline. Audit sampled false waits and real misses, including unknown inputs and changes that never publish. If the scoring rule or merge policy changes mid-week, split and rerun the comparable window rather than comparing unlike periods.
- **Interfaces:** Consumes A's observations, existing wait history, conflict send-back records, and landed PR history. Produces the weekly score-only baseline and example reviews for F. Skills and dotfiles supply ordinary work and merge history, not product patches.
- **Acceptance:** [ ] Report per-repo raw send-backs and distinct PRs, landed PRs, send-backs per 100 landed PRs, tip-merge share, hypothetical wait distribution, idle capacity with other eligible work, unknowns, and misses. Use send-back head deduplication and mark missing data rather than treating it as zero. [ ] Audit observed conflicts against the start-time verdict and sample predicted waits against historical trial merges where both heads exist. [ ] Contrast with the p9m.7 cut, but name the score-only week as the enforcement comparison.
- **Pack slice:** The admission decision records an observation instead of blocking for the first week.

### F. Review the pilot and enable one enforced week · docket, operating docket, skills, and dotfiles

**Blocked by:** D and E. **Demo:** show the owner which collisions the pilot would have prevented and which disjoint work it would have delayed. Enable enforcement only after the separate decision in the spec.

- **What it delivers:** Review misses, unknowns, and needless waits against E. With owner approval, enable for a week and repeat the same measurement for actual delays. Keep mode changes local; record the change and retain the rollback to score-only. If evidence is inadequate or the owner declines, leave enforcement off and record why.
- **Interfaces:** Consumes the score-only report from E and the verification result from D. Uses B's mode setting and the existing coordinator path across all three repos. Produces the comparable enforced-week report for the epic.
- **Acceptance:** [ ] Evidence and owner decision are recorded before the switch. [ ] Compare actual median and p90 collision wait, idle capacity with eligible disjoint work, and conflict send-backs per 100 landed PRs against E. Target a lower docket conflict rate with no collision-only idle slots when disjoint work can run. Report counts even if the result is inconclusive. [ ] Rollback removes blocking while preserving evidence and unresolved launch state. No wider area lock, file split, or merge-policy change.
- **Pack slice:** Full “Wait without holding the slot” flow and recovery paths.

Frontier: A first. After A, B and E can run in parallel. Then C after B, D after both implementations, and F after D plus the pilot. For the owner review: is this the right granularity, are these real blocking edges, and should any slice be split or combined? Do not publish tickets before that decision.

## Final gate

The initial draft commit was `185e8317`, the owner-decision update was `c4a610f1`, and the final clean worktree head is `dcd8c0303347335c75de9fb66321bedff6ede0da`. The worktree merged both announced integration tips, `dc42cf17` and `671c40a0`, from the current cached ref. `git diff --check 671c40a0...HEAD` passed; relative to the integration tip, the branch still changes only the three planning documents. Recorded gate command list, in order:

1. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`

Executed from `~/dev/utils/docket` as `timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.19 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. The two `closeout.py` paths in the brief resolve to the same file. Exit 0 on `dcd8c0303347335c75de9fb66321bedff6ede0da`; `builds/docket-p9m.19/gates.json` records the passing head and local tracking base `671c40a015c4ab38f7aec37f91845e89d9dcfa1c`.

```text
check_gate docket-p9m.19: ok
gates spec/docket-p9m.19-collisions: ok
```

Herdr gate terminals `t45c`, `t48c`, and `t493` exited. No fresh pi test sessions or scratch windows were started.

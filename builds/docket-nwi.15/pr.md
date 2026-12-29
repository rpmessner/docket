## Summary

Tickets: docket-nwi.15

Adds verify-slots, an opt-in exhaustive check of build-slot capacity: five breadth-first searches over the real slot reader and replay, and CLI tests with a fake Herdr. It pins one new over-grant, filed as docket-nwi.52; this change doesn't change slot behaviour.

- `.agents/skills/verify-slots/` runs five opt-in breadth-first searches against the real slot read and replay. It checks the capacity bound after each step, including between reads. The model runs two project coordinators and a window reader, retaining the launcher's grant ID across reads, expiry, and successful redemption. It counts working turns from the model, even when Docket later calls one ungranted.
- `crates/docket-cli/tests/slot_lock.rs` uses a fake Herdr scan handshake to check the real CLI's lock and history append, including an overlapping window read. A third test reproduces the startup gap through the real CLI with fake Herdr replies.
- The saved patch became `0fd57dc30d7d5ed164c6321cd4bf249a33fa3976`. The cherry-pick conflicted in `crates/docket-core/src/slots/reading.rs` only: kept `mod collision_model` and added the test-only `mod capacity_model`. The first hook refused the old `docket-yvy` Visual change text; as directed, took the existing main copy. The merge of `7a422b75ccd0770afece2a6110f3cbfde73ea1b8` (`cb77a490b40af75fd835fbde7367989b6686d8d5`) had no conflicts. Against that merged main, the diff stays in the six allowed paths and has no ticket diff. Both temporary slot-count mutations and the ID mutation are restored; `reading.rs` differs from main only by the test module declaration.

### New known gap: no status, then idle, then working on turn zero

1. Total is one. Apple redeems its new-build grant and opens a labelled terminal with no agent status. A reader logs `Started` and counts it as running.
2. The terminal reports `Idle` with the same address, creation time and turn zero. A reader logs `Freed` for Apple, then grants Pear the only slot.
3. Apple's same turn reports `Working`. Both concurrent CLI capacity reads count Apple as running and now mark it ungranted. Pear's own read still lists its live grant. One running plus one granted exceeds one, even though Apple redeemed correctly.

`turn_evidence` accepts the labelled no-status terminal as working (`reading.rs:1108`); `event` then handles idle while `Running` as `Freed` (`reading.rs:631`). The opt-in model pins the nine-step shortest overflow and the CLI test at `slot_lock.rs:289` pins the two read results. The CLI replay uses fake Herdr; no claim about how often production reports this transition.

The original docket-nwi.25 self-fix and docket-nwi.27 idle-first regressions pass. The full CLI slot suite also passed docket-nwi.32's `a_released_self_slot_is_free_after_its_terminal_closes`. The new model requires refusals for both lapsed and replaced grant IDs, and the CLI slot suite passed its held/expired reassignment cases. The old .32 and .33 known-gap assertions are not retained.

## Evidence

Each edit was made separately in `reading.rs`. Each focused Cargo test ran with `DOCKET_CAPACITY_EXHAUSTIVE=1` and exited 101 on an assertion, not a compile error. After restoring all three, the full skill script passed again.

| Mutation | Search and shortest trace |
| --- | --- |
| Omit `Granted` in `slot_use` | `two_readers_one_slot`, `t7cf`: Docket ready → read grants Docket → Skills ready → another read grants Skills. `2 slots held with a total of 1`. The first run (`t7cd`) found the earlier free-count mismatch; the verifier now reports the shortest actual overflow in preference to that undercount. |
| Omit `Launching` in `slot_use` | `two_readers_one_slot`, `t7ch`: Docket ready → coordinator reads grant → Skills ready → Docket redeems, and that read grants Skills. Docket has not opened the terminal yet; `2 slots held with a total of 1`. |
| Drop the ID check, retain the job check in `prepare_redemption` | `lapsed_grants_and_failed_launches`, `t7cj`: Docket ready → coordinator reads ID 3 → five minutes → five minutes → window lapses ID 3 → old ID refused, but coordinator's read lifts the pause and grants a replacement → retry of ID 3 succeeds. `redeemed without the live grant ID and job`. |

## Merge Danger

**Door:** two-way

Test-only: a skill script, a test-only model module and CLI tests. Production slot code is unchanged.

**Blast Radius:** tests

The verifier is opt-in and takes several minutes; the workspace gate doesn't run it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

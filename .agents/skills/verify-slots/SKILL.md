---
name: verify-slots
description: Check machine-wide build capacity when changing the slot lock, lifecycle, ranker, history replay, or grant redemption and release.
---

# Verify build-slot capacity

Unused grants, launches and running builds must fit within the machine's total, regardless of which reader takes the lock first. Tickets only waiting do not hold slots. This check covers launches that follow the grant protocol; it cannot prevent somebody starting a terminal outside it. See [build slots](../../../docs/specs/build-slots.md), decisions 19 and 21–23, and the [design pack](../../../docs/specs/build-slots.design.md).

## Run

From the repository root, with mise Rust and the locked dependencies cached:

```sh
timeout 900 bash .agents/skills/verify-slots/verify-slots.sh
```

The script sets `DOCKET_CAPACITY_EXHAUSTIVE=1`. Default workspace tests skip the searches but run the CLI tests. The script prints state, transition and projection audit counts. A compile error, missing dependency, state limit or timeout is not a pass.

## What is checked

- **Capacity.** A breadth-first search (`crates/docket-core/src/slots/reading/capacity_model.rs`) calls `read_with_collisions` and `replay`, not copies of the ranker or lifecycle. It counts each ticket holding a grant, launch reservation, startup reservation or self slot, plus each redeemed launch not yet delivered and each terminal starting or working. A turn stays in the count even if a reader wrongly relabels it ungranted. It checks every transition, including between reads, and checks each read's free count.
- **Redemption.** A coordinator can keep an old grant ID while another reader acts. A successful `redeem` must name the live ID and job. The clock case requires refusals both when the read lapses an unused grant and when a different live ID has already replaced the saved one. A launch can open a terminal only after successful redemption. A coordinator can also cancel its redeemed launch before it starts.
- **Board rescheduling.** Two real CLI tests save Ready → Backlog → Ready between slot reads: a new poll must replace the unused grant, and a launcher using the previous ID must be refused even if it redeems before another poll.
- **Withdrawal.** The finishing search requires successful withdrawals of both waiting asks and unused grants, and a refusal after redemption. It keeps any saved grant ID after a withdrawal, so a later redeem still has to match the live grant. The CLI tests check immediate reranking and a fresh process's replay.
- **Serialization.** `crates/docket-cli/tests/slot_lock.rs` runs real `docket` processes on scratch repos. The first reader's fake Herdr scan waits at a handshake. During that scan the machine lock is held and no grant has been written. An overlapping window read reports no allocation; a second CLI reader sees no remaining slot. The search can therefore treat lock → Herdr snapshot → replay/rank → append as one step. It does not model Git or forge evidence fetched before the lock.

A world contains ticket facts, a bounded clock, a grant ID each coordinator last read, a redeemed-but-not-delivered launch, and terminal status and turn. The window and the coordinators may read in any order. The history key keeps replayed record state, timestamps, project pauses and starts, and whether each saved ID matches the live ID. It drops replaced journal lines and absolute grant IDs: a stale ID cannot become current again. Every 25th merge of equivalent states checks all enabled successors against both histories. If the projection disagrees, fix the key before interpreting the proof.

| Search | Bound | States / transitions |
| --- | --- | ---: |
| `two_readers_one_slot` | Two projects, one ticket each, one slot; idle startup and handoff after a turn ends | 190 / 800 |
| `lapsed_grants_and_failed_launches` | Same, plus holds, cancellation and up to three five-minute ticks | 70,032 / 464,796 |
| `three_tickets_two_slots` | Three tickets across two projects; checks for double counting on no-status startup | 5,088 / 25,964 |
| `finishing_rounds_and_self_builds` | One slot; first ticket can enter review, withdraw a fix ask or unused grant, send one fix into its stopped terminal, or redeem and release a self build | 994 / 7,730 |
| `bare_then_idle_keeps_a_redeemed_slot` | One slot; first terminal can start with no reported status | 202 / 882 |

These bounds use a fixed total, lending on, one terminal per ticket, unparked projects with no repo caps, and no collision enforcement. They do not cover arbitrary machine sizes, owner changes to limits, out-of-protocol starts, restore/restart of terminals, report changes, failed storage or an unavailable Herdr. The binary lock checks exercise a specific overlap, not every OS process schedule. For enforced grants, also run `verify-collisions`.

## Startup regression: no status → idle → working on turn zero

A labelled terminal that proves redemption keeps the slot when its turn zero reports no status, then idle. When that turn reports working, it continues the same launch. The model checks the capacity bound at each transition; `startup_idle_keeps_the_redeemed_slot` replays the sequence with one slot and two CLI readers. `idle_after_working_frees_the_slot` checks the converse: after a read sees real working status, idle frees the slot for the next ticket.

## Maintain

Production sync: `930b879183005af06692814562bdf847492ac803`. Diff the following seams from that SHA before trusting a pass after a change:

| Seam | Check |
| --- | --- |
| `crates/docket-core/src/slots/reading.rs`, `lifecycle.rs`, `rank.rs`, `history.rs` | The search exercises these directly. A replay field affecting a later read belongs in `key`; a new slot-holding state belongs in `held`. |
| `crates/docket-core/src/herdr.rs` | `Terminal::build`, `live_build_turns`, `initial_unreported_turn`, and launch identity are exercised with fake terminal replies. Compare reachable status changes with the model. |
| `crates/docket-cli/src/slots.rs` | Check `RankInput` against the harness's hand-written `sight`; check `Machine::read_with` still holds the lock across snapshot and append. |

A failure prints a shortest numbered trace. Replay it at the CLI seam before naming a new product gap. If a step cannot occur, fix the harness and explain why. If a required milestone is missing, the check no longer exercises that behavior. Explain changed counts, rerun the seeded checks, then update the table and sync SHA.

### Seeded checks

In disposable edits to `crates/docket-core/src/slots/reading.rs`, one at a time:

- In `slot_use`, omit `State::Granted` from `occupied`. Expect `two_readers_one_slot` to report two slots held with a total of one after consecutive reads grant both tickets.
- In `slot_use`, omit the `State::Launching` entries from `occupied`. Expect `two_readers_one_slot` to report two slots held with a total of one while the first redeemed launch has not yet opened.
- In `slot_use`, add every `State::Starting` entry even if its ticket is in `seen.working`. Expect `three_tickets_two_slots` to report zero free slots instead of one after reading a no-status launch.
- In `prepare_redemption`, keep the job check but remove the grant ID check. Expect `lapsed_grants_and_failed_launches` to reject a successful redeem using a replaced ID.

Run the affected search with the opt-in variable. A compile error does not count. Restore each edit, verify that production code is unchanged, and run the full skill script again.

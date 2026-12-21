---
name: verify-slots
description: Check build-slot capacity when changing the slot read under the machine lock, the slot lifecycle, the ranker, wait-history replay, slot use counting, grant lapse, or `docket slot ask/self/release`.
---

# Verify build-slot capacity

Unused grants, launches and builds that hold a slot never number more than the machine's total, whichever of the window's 3 s slot poll and the coordinators' `docket capacity` and `docket slot` commands reads first, and a turn that started without a grant is marked `Started without a slot grant` rather than counted as granted. Otherwise two readers could give the last slot to two builds and the machine would run more builds than the owner set. See [build slots](../../../docs/specs/build-slots.md) and its [design pack](../../../docs/specs/build-slots.design.md).

## Run

From the repository root, with mise Rust and the locked dependencies cached:

```sh
timeout 900 bash .agents/skills/verify-slots/verify-slots.sh
```

About 1 minute of searching after the build on an idle machine, using up to 1.2 GB per search thread (three threads by default; lower `RUST_TEST_THREADS` on a small machine). Tested with Rust 1.100. There is no separate model checker and no translated model: the search is Rust tests that call docket's own slot read. `scripts/gate.sh` runs the smallest search and the binary test; the others are `#[ignore]`d and run only here.

## What is checked

Two layers, each covering what the other assumes.

**The search** (`crates/docket-core/src/slots/reading/capacity_model.rs`) walks, breadth first, every order of these steps in a small machine: a ticket's records change (ready with Go, held, in review, closed); a terminal labelled `ticket=<id>` opens (with no agent status, idle, or working), its agent appears, a working turn starts or ends, it closes; the clock moves 5 minutes (a grant lasts 10); and a reader takes the lock and reads. The readers are the window's poll and each project's coordinator running `docket capacity`, `docket slot ask <id> fix_round`, `docket slot self <id>` or `docket slot release <id>`. Every read is a call to the real `read_with_collisions`, and every job state comes from the real `replay`, so the lifecycle table, `rank_admitted`, `slot_use` and the lapse rule are the code under test. Tickets, terminals, the clock and who reads when are modelled. Ticket records may change to any value between reads, which covers a reader that loaded them before it got the lock.

After every step it checks:

- **Capacity** (`over_total`): tickets whose history record holds a slot (granted, launching, starting, or a running `--self` build, not marked ungranted) plus tickets with a terminal Herdr counts as building, not ungranted, are at most the total.
- **Honest reads** (`misreport`): each read's `free` is the total minus every holder, ungranted ones included, and each ungranted building turn the history knows is in the read's `ungranted` list.

**The binary test** (`crates/docket-cli/tests/slot_lock.rs`) runs the real `docket` with a slow fake `hc`. It checks that the machine lock is already held, and no grant written, while a read scans Herdr; that the window's read arriving then ranks nothing and writes nothing; and that a second `docket capacity` arriving then waits, sees the first grant and reports no free slot. This is what lets the search treat a read as one step.

### Projection and bounds

A state is the tickets' records, one terminal per ticket (created time, turn number, agent status, whether it began building with no slot held for it), how many terminals each ticket may still open, and the history. Two histories count as the same state when `file_key` agrees: per ticket the replayed lifecycle state, project, job kind, whether it has a Go time, its grant's age in clock steps and slot kind, reservation, claims, lapsed and ungranted marks, the turn its terminal was seen on and `--self` completion; the order of project starts with ties and starts made at the current time marked; and pauses. Absolute times and line counts are dropped. The projection is audited, not assumed: on every 25th merge of two histories with the same key (every merge in the gate's search) both are stepped through every enabled step and must log the same lines and reach the same keys. An audit failure reads `the projection merges histories that act differently` and is a fault in `file_key`, not in docket.

Each search is exhaustive within its bound and pins its state and step counts:

| Test | Machine | States |
| --- | --- | --- |
| `two_projects_one_slot_without_a_clock` (gate) | 2 projects, 1 ticket each, total 1; no clock, no closing | 2,720 |
| `two_projects_one_slot` | the same with clock, holds and closing | 98,208 |
| `one_project_two_tickets_one_slot` | 1 project, 2 tickets, total 1 | 47,700 |
| `a_parked_projects_builds_still_count` | 2 projects, one parked | 15,012 |
| `a_launch_seen_idle_or_without_a_status_keeps_one_slot` | one ticket's terminal may open in any status | 176,328 |
| `fix_rounds_and_self_builds_without_a_clock` | one ticket with fix-round asks, `--self`, release, review, a second turn | 34,104 |
| `fix_rounds_and_self_builds_with_lapses` | the same with the clock, without holds or closing | 130,630 |
| `three_tickets_two_slots` | 3 tickets in 2 projects, total 2; no clock, no closing | 174,256 |
| `careful_coordinators_keep_the_property_but_a_lapse_can_pass_the_total` | coordinators open a terminal only after their own read listed the grant | 5,321 |

A pass says nothing beyond these: at most 3 tickets, 2 projects, total 2, one terminal per ticket at a time, lending on, no per-project caps. Not modelled: collision enforcement (`redeem`, `Launching`, invalidated grants), design-doc jobs, report rounds, a clock that goes backwards, readers that disagree about the total, torn or unwritable history, Herdr being unreachable, and grant notices. The binary test covers one interleaving on Linux timing, not all of them. The window's incremental `Cursor` read is assumed equal to a full read.

### Known gaps the check pins

Both hold in today's code and are asserted so a fix is noticed. Neither breaks the property as stated; do not change the property to cover them without the owner's decision.

1. **A grant can lapse between a coordinator's read and its start.** `careful_coordinators…` expects a path where a coordinator reads its grant, 10 minutes pass, another read logs `Lapsed` and grants the slot elsewhere, and the first coordinator then opens its terminal: the machine is one build over its total, and docket marks that turn ungranted. The same happens when the ticket is held between the read and the start. Unenforced projects have no step that turns a grant into a start under the lock.
2. **A stuck `--self` slot.** `fix_rounds_and_self_builds_without_a_clock` expects a path where `docket slot self <id>` is followed by `docket slot release <id>` while the ticket's terminal is still working: the next read logs the turn as an ungranted start with job kind `self`, and after the terminal closes the record keeps one slot (`running 1`, `free 0`, listed under `ungranted`) until the ticket closes or is released again. Replayed against the real binary on 2026-12-20.

If either assertion fails with `update the known gaps`, the gap was closed: confirm with the trace, require `None` in that test, and move the entry out of this list.

## Read the result

A failure prints what was wrong, then the shortest path to it as numbered steps in docket's words, with the history lines each read logged:

```
2 slots held with a total of 1: {"docket-1", "skills-1"}
1. docket-1 is ready with Go
2. skills-1 is ready with Go
3. the window's slot poll takes the lock and ranks
   logs: Startable docket-1, Waiting docket-1, Startable skills-1, Waiting skills-1, Granted docket-1 Guaranteed
4. the window's slot poll takes the lock and ranks
   logs: Granted skills-1 Guaranteed
```

- `granted and running builds exceed the total` or `a read misreports its slots`: replay the path by hand against `sight` and `read` in the harness. If each step is something the real machine can do, it is a bug in docket: stop and report it in those steps; do not relax `over_total`, `misreport` or the step list to pass. If a step is impossible in the product (for example a status Herdr never reports), it is a modelling error: fix the harness and say why in the commit.
- `the search reached a different set of states`: the property held but the reachable states changed. Expected after an intended change to the lifecycle or ranker; explain the change, then update the pinned counts. Unexpected otherwise.
- `the search stopped at its state limit`: not a pass. Shrink the bound or raise `limit`, and record the new size here.
- `slot_lock` failures name the broken hold: `the machine lock was free while a read scanned Herdr`, `the window ranked slots while another read held the lock`, or a second reader that was granted. On a machine too loaded to start `docket` within about 1.5 s the window assertion can fail falsely; rerun it alone before reporting.
- A compile error, a missing tool or a timeout is blocked, not a pass.

## Review and maintain

Sync: `333b2cb8be7d71d994eeb29c31d0e04ad93fee72`. Diff these paths from sync before trusting a pass:

| Path | Correspondence to check |
| --- | --- |
| `crates/docket-core/src/slots/reading.rs` | `read_with_collisions` is still the one entry every reader uses; `replay`, `observe`, `event`, `apply`, `act`, `slot_use`, `rank_and_report`, `GRANT_FOR`, `expiry`. The harness's `covered` and `View::holding` name the same slot-holding states as `slot_use`. |
| `crates/docket-core/src/slots/lifecycle.rs` | The `docket_fsm::machine!` states and events. A new state needs a place in `file_key`, `covered` and `holders`. |
| `crates/docket-core/src/slots/rank.rs` | `rank_admitted`: free slots are the total minus the occupied list. Exercised, not copied. |
| `crates/docket-core/src/slots/history.rs` | `History::{lock, read, append}` and `WaitLine` fields. A new field that changes replay belongs in `file_key`. |
| `crates/docket-core/src/herdr.rs` | `Terminal::build`, `ticket_terminals`, `live_build_turns`: which terminals count as building. `snapshot` in the harness asserts its own "building" equals the real one. |
| `crates/docket-cli/src/slots.rs` | `Machine::read_with`: lock, then Herdr scan, locked history read, rank, append, unlock; the window waits zero and coordinators `LOCK_WAIT`. `rank` sorts tickets into `Seen`; the harness's `sight` mirrors it by hand, so compare them line by line. |

1. Decide whether the change touches a row above. If not, the check does not apply.
2. Run the command. For a change meant to alter slot behaviour, update `sight`, `steps`, `file_key` or the bounds to match, keep `over_total` and `misreport` as they are unless the owner changed the property, and update the pinned counts and this file's tables.
3. Run the seeded-bug check below once after any change to the harness.
4. Move the sync SHA only after confirming each row still describes the code at the new commit. Use `/maintain-formal-verification-skill` after unchecked changes to the covered paths.

### Seeded-bug check

In disposable scratch edits, one at a time, with the same command:

- In `slot_use` (`reading.rs`), drop `State::Granted` from the last `occupied.extend` filter. Expect exit 101, nine searches failing with `granted and running builds exceed the total` (two reads in a row grant both tickets) and `slot_lock`'s second reader granted `pear-…`.
- In `rank_admitted` (`rank.rs`), make the first `if free == 0` never true. Expect exit 101 and eight searches failing with the same message, on a path where one read grants both tickets.
- In `Machine::read_with` (`docket-cli/src/slots.rs`), move the `snapshot()` call above the `history.lock` call. Expect the searches to pass and both `slot_lock` tests to fail.

A compile error does not count. Restore each edit, confirm `git diff` shows no product change, and rerun until the command exits 0.

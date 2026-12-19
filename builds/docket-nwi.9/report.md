# docket-nwi.9 report: slot rule core

Status: complete. Branch `feat/docket-nwi.9-slot-rank`, HEAD `7f4cf0c2`. Not pushed.

## What changed

All of it is in `docket-core`. It does no IO and reads no clock.

- `src/slots/lifecycle.rs`: the job slot lifecycle as one `docket_fsm::machine!`. It has 6 states and 9 events, and every row of the spec table is in it, including both refusals: granted + ranked again gives `OneGrantPerJob`, and running + ranked or slot needed gives `NoPreemption`. The machine declares all 54 state/event pairs, and every pair the spec doesn't list is a named refusal. `Done` is final: a later round on the same ticket is a new job. Whether a job is finishing work comes from its `JobKind`, not from a separate state. The generated diagram matches the pack's.
- `src/slots.rs` holds the types from the ticket's Interfaces: `Job`, `JobKind` (with `finishing()`), `Size` (medium by default), `Occupied`, `SlotSettings { total, projects (in project order), lending }`, `ProjectSlots { name, parked, cap }`, `Grant { ticket, project, kind, slot, why }`, `Slot` (Guaranteed, Shared or Lent), `Tier` and `Why` (Guarantee, a `Tier`, or `Room` when nothing was left waiting).
- `src/slots/rank.rs`: `rank(jobs, occupied, settings, paused, last_start) -> Vec<Grant>`, which is pure.
  - Pass 1, the guarantee: each unparked, unpaused project with a waiting job and nothing granted or running. Longest since its last start goes first, and a project that never started counts as longest.
  - Pass 2, shared: by `TIERS`, under project caps. Caps apply after the guarantee.
  - Lending is implicit. With `Lending::On` (the default), pass 2 may fill every free slot, and grants beyond the shared limit are marked `Lent`. `Lending::Off` is kept only so the replay can run the nwi.7 rule.
  - A ticket already in `occupied` is never granted again.
- `src/slots/inputs.rs`:
  - `unblock_counts(repos)` counts through `blocked_by` and kept ticket holds, to depth 3, across all the repositories passed in. It follows every reached ticket but counts only open Go tickets, and ignores parent links.
  - `unblock_count` is the shared core, which the replay also uses.
  - `go_clock(repos, id, zone)` returns the ticket's own Go, or for an inherited Go the later of the epic's Go and the start of the filing day in `zone`.
  - `job(...)` builds a `Job` with project = repo prefix, the ticket's priority, size medium when missing, and the unblock count.
- `src/repository/store/holds.rs`: new `pub(crate) ticket_holds()` listing (holder, target) for holds that wait on a ticket, whose holder is open and whose Go is still present.
- Tests:
  - `tests/slots.rs`: nwi.7's 11 prototype tests are ported. The 9 rank tests run under the prototype's rule, plus lending-on variants where the result differs. The 2 unblock tests became `slot_inputs.rs` on real repositories. Also here: the exact tier order, one case per tier (winner better on that tier, equal above it, worse below it) plus finishing work ordered by a later tier, more unparked projects than the total, reclaim before finishing work elsewhere, paused, caps, a held ticket, and a proptest of the spec rules.
  - `tests/slot_lifecycle.rs`: the spec rows, all 54 pairs, and pinned matrix and mermaid fixtures.
  - `tests/slot_inputs.rs`: unblock counts and the Go clock on real temporary git repositories.
  - `tests/slots_replay.rs` with `fixtures/slots/replay.json`, trimmed by `fixtures/slots/trim.py` from `builds/docket-nwi.7/timeline.json` through the prototype's own loader. The script also records the prototype's grants. Rerunning it gives the same file (same sha256).

## Decisions taken during the build

- **Ticket-ID tie-break** (asked; coordinator chose (b), natural order). The prototype compared IDs bytewise. With bytewise order, all 682 prototype grants reproduced exactly. With natural order, 16 grants move: the docket-xg4 siblings, which share a Go clock, and the jobs queued behind them (docket-iim, later rounds of xg4.4, .11 and .14). They are pinned by job and ticket in `MOVED` with a comment saying why. (I said "21" in the question; that counted list positions. It is 16 grants.)
- Times in the replay are integer microseconds, because the workspace forbids float arithmetic. The prototype's float sums put some grant times 1 µs off the exact ones, so the grant comparison allows 1 µs.

## Evidence

The replay at total 8, asserted exactly:

| | Go → start p90 (h) docket / skills / dotfiles | slot-wait p90 (min) docket / skills / dotfiles | idle minutes with work waiting |
| --- | --- | --- | --- |
| Lending off | 0.91 / 1.20 / 0.80 | 4.9 / 1.4 / 10.5 | 305.6 (prototype 305.3) |
| Lending on | 0.91 / 1.20 / 0.80 | 0.0 / 0.0 / 9.7 | 0 |

The replay also asserts that 666 of the 682 grants match the prototype's job, slot and time to within 1 µs, and that the other 16 are exactly the pinned list.

- Mutation checks, all reverted afterwards: disabling hold edges failed the unblock test. Skipping the guarantee pass failed 9 tests, including the proptest. Forcing every pass-2 grant to be Lent failed 11.
- Final gate, run from the main checkout under the lock, at `7f4cf0c2` after merging the integration tip a68ab306:
  `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.9 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`
  Output: `check_gate docket-nwi.9: ok` / `gates feat/docket-nwi.9-slot-rank: ok`. The closeout script keeps output only when a gate fails. The same gate also passed at fcc06f34 and 6508c43c, before the later merges.

## Commits

- `69e5311a` feat(docket-nwi.9): slot lifecycle machine, pure rank, inputs and replay
- `fcc06f34` refactor(docket-nwi.9): narrow the slot inputs API and tidy tests
- merges `7cfeae00`, `6508c43c` and `7f4cf0c2` of origin/feat/docket-dnc.37.3-split-desk (a54f77f3, eef7354c, a68ab306)

## Review (code-review against 44217cb9, run in this session)

### Standards
- Fixed (Minor): `waiters` and `open_go` were needlessly public; they are now private. `Repository::ticket_holds` is now `pub(crate)`.
- Fixed (Minor): a test was named `..._until_seen`, but the rank has no "seen" step, so I renamed it. A misleading test comment is corrected, and a `map_err` workaround in the lifecycle test helper is gone.
- Open (Minor): `Lending` exists only so the replay can run lending off. Nothing in production sets `Off`. It is kept because Acceptance requires the lending-off replay, and its doc comment says so.

### Spec
- Every Acceptance line holds. The one change is that "the prototype's grants" became natural order with 16 pinned moves, by coordinator decision, which the coordinator is noting on the ticket.
- No unrequested features. `Why::Room` and `Why::Tier` fill the `why` field from the Interfaces.

### Risk
- Additions only: a new public `slots` module and a read-only holds accessor. No persistence, wire format, settings or CLI change. The 210 KB replay fixture is one JSON line, so it doesn't add diff noise.

## Remaining and discovered work
- Nothing remains for this ticket.
- For nwi.10 (settings): `SlotSettings.projects` expects project order already resolved, with unlisted repos appended in `repos` order. Projects are named by repository prefix. Caps are `usize`; `Limits.global` is `u32`.
- For callers: `go_clock` needs a time zone for the filing day. The nwi.7 data used US Eastern; the real caller should probably pass the system zone.

## Process notes
- Four `git commit` attempts failed with `Unable to create '.../worktrees/slotrank/index.lock': File exists`, although no lock file existed when I checked. Plain retries then succeeded. One retry committed everything staged under a short message, so I amended it before anything was published.
- I started no test sessions and opened no windows, so nothing needs `hc kill`.

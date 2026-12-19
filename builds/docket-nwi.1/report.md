# docket-nwi.1: what docket knows for ranking waiting work across projects

Read-only research, 2026-12-19 04:20 UTC. Code is cited from docket's work branch
`feat/docket-dnc.37.3-split-desk` at `f538a2dc` (`docket.toml` names it the work branch; the main checkout's `main` at
`8b9a5d5c` is older). Dispatch is cited from `~/dev/utils/skills/skills/dispatch` at skills `9bec206`.
Paths `crates/...` are relative to the docket repo. All times are UTC.

## Summary

- Docket ranks each project separately: priority, then ticket ID. Go time, unblocker count and in-flight work play no part.
- The running count is global and covers every project, because one Herdr snapshot is shared. `next` is still worked out
  per project, so every coordinator is offered the same free slots and the first launch takes them.
- Fix rounds, resumes, restarts and design rounds never enter `next`. Each takes any free slot (`remaining > 0`) outside
  the ranking. A round sent into a live terminal skips the capacity check, and coordinator `--self` builds are not counted.
- Docket does not record when a ticket became ready, when it began waiting for a slot, or when it was granted one.
  The Go mark is deleted when the ticket closes. So docket cannot measure slot waits from its own records.
- On 2026-12-18 the docket coordinator worked around these gaps by hand. It filed 19 holds that read "waiting for a build
  slot (8 of 8 in use)", pointed them at an unrelated ticket as a stand-in target, and wrote its own launch order into
  the hold reason.

## 1. Ranking inputs docket has today

| Input | Where it lives | Used to rank today? |
| --- | --- | --- |
| Priority | ticket frontmatter `priority` (`crates/docket-core/src/ticket.rs:235`) | Yes: the first sort key (`crates/docket-core/src/repository.rs:512-516`) |
| Ticket ID | natural sort | Yes: the tie-break (`repository.rs:515`) |
| Go mark and its time | `GoMark { by, at }` (`ticket.rs:74-79`), stored in `<git-common>/docket/go/<id>`; inherited from an epic through `go_source` (`repository.rs:485`) | No. Only eligibility uses it (`repository.rs:506-511`). The mark is removed on close (`crates/docket-core/src/repository/store.rs:273`, `:293`) |
| Go time after close | `<git-common>/docket/notices.json` → `ready.<id>.mark`, kept for the ready notice | No. This is a side effect of notice dedup, not a record |
| `blocked_by` and foreign blockers | frontmatter (`ticket.rs:221`, `:224`), resolved across configured repos (`crates/docket-core/src/repository/blockers.rs:178`) | Only as a gate (`graph::eligibility`). Docket keeps no reverse count of how many tickets wait on a ticket |
| Holds | `Hold { reason, waits_on, by, at, approved_at, recheck }` (`crates/docket-core/src/pickup.rs:172-189`); kinds Owner, Instruction, Rescope, Ticket, Ask, Pull, Condition (`pickup.rs:45-53`); targets resolved against all configured roots (`crates/docket-core/src/repository/store/holds.rs:354-367`) | Only as a gate (a held ticket leaves `next`). Docket has no count of the tickets waiting on each target, and the hold file goes when the hold is released |
| Pickup | `Pickup` enum: building, turn_ended, build_blocked, build_error, held, needs_design, in_review, waiting_on_you, waiting_for_slot, waiting_for_undo, unclaimed (`pickup.rs:261-273`); rule order in `dispatch` (`pickup.rs:365-388`) | Only `unclaimed` tickets enter the slot ranking (`crates/docket-cli/src/output.rs:426-428`) |
| Slot wait | `Capacity::slot_waits` skips the first `remaining` unclaimed tickets and marks the rest waiting (`crates/docket-core/src/capacity.rs:71-90`) | This is the ranking itself, run per repo |
| Stage | frontmatter `stage` (`ticket.rs:238`), which mirrors the last `Stage log` line in `loop.md` (dispatch `SKILL.md:25`). Factory stages include `correct`, the fix round (`skills/factory/factory.yaml`) | No |
| Fix rounds and round state | `loop.md` `Fix rounds:`, parsed into `fix_rounds`, `round` and `state` (`prepared`, `launched`, `round prepared`, `round launched`) (`crates/docket-core/src/doc/loop_record.rs:32-57`, `:274-288`, `:362-376`) | No. Only takeover, self-build detection and notices read it (`crates/docket-core/src/herdr.rs:211`, `:553`; `crates/docket-core/src/coordinator/notices.rs:75`) |
| Design state | `needs_design` with `why` (`missing`, `incomplete`, `not_approved`, `pending`) from `question::design_wait` (`crates/docket-core/src/question/design.rs:358`) | No. needs_design tickets are excluded from `next` and never become `waiting_for_slot` |
| Limits | `[builds] global` in `~/.config/docket/config.toml` (now 8); optional per-repo `repo_limit` (`capacity.rs:19-26`, `:105-135`) | `remaining = min(global − running, repo_limit − repo_running)` |
| Running | Herdr terminals with a `ticket=` label whose agent is working (`herdr.rs:128-140`, `:684-705`) | The count every project shares |

`docket capacity --json` (`crates/docket-cli/src/capacity.rs:35-77`) returns `limit`, `running`, `ids`,
`repo_running`, `remaining`, `status`, `next` (this repo's unclaimed tickets) and `excluded` counts by pickup.

## 2. Finding the other projects

- `docket guard paths --json` names the config `~/.config/docket/config.toml`. Its `repos` list has 7
  roots and `parked` has 4 of them, so docket, skills and dotfiles are unparked. `coordinator::Config` holds `repos`,
  `parked`, `coordinators` and related fields (`crates/docket-core/src/coordinator.rs:18-26`).
- What reads across projects today:
  - Blockers and hold targets in other repos (`Repository::load_with(root, roots)`, `repository.rs:152`; `holds.rs:354`).
  - The window, which loads every configured repo and computes slot waits repo by repo
    (`crates/docket-window/src/go/pickup.rs:111-133`).
  - The ready notice recheck (`crates/docket-core/src/remote/notify.rs:84-100`).
  - The Herdr running count, which is machine-wide (`herdr.rs:684-705`).
- What cannot read across projects: `docket capacity` and `docket ready --go` read only the checkout they run in
  (`capacity.rs:35-52`). No command returns a merged queue or decides which project gets the next slot. The per-repo
  `next` is "the first `remaining` unclaimed tickets of this repo" (`capacity.rs:84-88`), so each project's `next` can
  list the same free slot.
- Dispatch's `ready-repos.py` walks `~/dev` and runs `docket ready --json`, which lists ready tickets, not Go
  (`scripts/ready-repos.py:41`). Coordinators use it to propose work, not to allocate slots (`launch.md:18`).

## 3. How coordinators use `next` and `remaining`

- `go-queue.md:17`: run `docket capacity --json` before and after each launch, and start only `unclaimed` IDs in `next`.
  Design rounds are the exception: they need only free capacity. A null `remaining` grants no slots.
- `go-queue.md:23`: leave slot waits (`waiting_for_slot`) to docket, with no hold.
- `launch.py start` (`scripts/launch.py:1209-1325`):
  - First launch: the ticket must be `unclaimed` in `ready --go` and in `capacity.next` (`:1302`, `:1319-1322`).
  - Resume, restart and adopted builds: allowed when the ticket is not in `next` if `status == available` and
    `remaining > 0` (`:1319-1322`). The same rule is in `launch.md:39`.
  - Design round: `pickups == ['needs_design']`; needs `status == available` and `remaining > 0`. It is never in
    `next` (`:1289-1297`; `launch.md:43`).
  - Fix round into a live terminal (`live` set): the `next` and `remaining` checks are skipped (`:1319`).
  - A stuck review (fix rounds over the factory limit) switches model, not priority (`:1254-1257`).
- `SKILL.md:82`: "Launch all buildable Go tickets within capacity". Each coordinator does this on its own wake, so slots
  go first come, first served across projects.

## 4. Measurements, last 7 days (2026-12-12 04:20 to 2026-12-19 04:20)

### Method

- **Go time:** `ready.<id>.mark` in each repo's `<git-common>/docket/notices.json`, plus `go.at` from the current
  `docket ready --go --json`. The notices records start on 2026-12-14 (docket), 2026-12-15 (skills) and 2026-12-13
  (dotfiles).
- **Build start:** the first pi session after the Go mark whose user message is `Read <repo>/builds/<id>/<brief>.md and
  do what it says` (`~/.pi/agent/sessions/*/*.jsonl`, using the timestamp of that message). agy builds come from
  `~/.gemini/antigravity-cli/log/cli-<local time>.log` files that name a `loop.md` worktree.
- **Rounds:** `Fix rounds` in `loop.md`, and extra session starts or brief sends per ticket.
- **Unblockers:** tickets that appear in another ticket's `blocked_by` in any of the three repos.
- Scripts are in the research scratchpad. They are read-only and not kept in the repo.

### Go → build start, per project

| Project | Go marks in window | Start found | Median | p75 | p90 | Max | < 15 min | 15 min–2 h | 2–12 h | ≥ 12 h |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| docket | 108 | 73 | 0.26 h | 5.05 h | 54.3 h | 73.2 h | 35 | 11 | 13 | 14 |
| skills | 54 | 32 | 0.02 h | 0.64 h | 2.85 h | 40.8 h | 22 | 5 | 2 | 3 |
| dotfiles | 11 | 7 | 0.01 h | 0.65 h | 1.41 h | 2.0 h | 4 | 2 | 1 | 0 |

- With an empty `blocked_by`, the medians are docket 0.08 h (n=62), skills 0.02 h (n=27) and dotfiles 0.01 h (n=6).
- Of docket's 14 waits of 12 hours or more, 9 are `docket-lqi.*` children sharing the epic's inherited Go mark of
  2026-12-14 20:21, which the epic's sequencing explains. Four more had blockers or were held (`lqi.14`, `lqi.17`,
  `2ht.7`, `6wr`, `sh3.7`). Docket keeps no record that could separate slot waiting from the rest.
- Go marks with no matched start:
  - docket: 35 = 13 open and not started, 10 coordinator `--self` builds, 10 closed with no `loop.md`, 2 epics.
  - skills: 22 = 17 agy builds with no log match, 3 self builds, 1 closed with no `loop.md`, 1 epic.
  - dotfiles: 4 = 3 self builds, 1 deferred.

### Fix rounds and resumes

| Project | Tickets launched | Extra session starts (resume, restart, fallback, round in a new terminal) | Rounds sent into a running session | Tickets with `Fix rounds` > 0 (rounds) |
| --- | --- | --- | --- | --- |
| docket | 320 | 79 | 3 | 8 (8) |
| skills | 137 | 5 | 14 | 18 (20) |
| dotfiles | 73 | 5 | 0 | 9 (11) |

None of these launches had a place in `next`. Every one took a slot by `remaining > 0` or with no check at all. The
snapshot now shows one in-flight fix round waiting: `docket-6wr`, held on `sk-m5k` in another project.

### Unblockers

- Go tickets in the window that other tickets list in `blocked_by`: docket 18 of 108, skills 6 of 54, dotfiles 0 of 11.
  The largest are `docket-2ht.2` (blocks 3), `sk-xr6.1` (3) and `sk-xr6.4` (3).
- Current holds by target (`ready --go` snapshot, 04:20):
  - docket: `docket-sh3.7` ×19 and `condition:harness` ×4.
  - skills: `sk-0kq` ×3, `sk-em2` ×1 and one instruction.
  - dotfiles: none.
- All 19 holds on `docket-sh3.7` give "waiting for a build slot (8 of 8 in use)" as the reason. Several add a launch
  order ("yz6, a05, then xsb, 5de and the xg4 rounds"). `docket-sh3.7` is a stand-in target: those tickets do not depend
  on it. `docket-u0h`'s hold says "Docket shows design-round slot waits as needs_design, not waiting_for_slot". So the
  wait-target count now overstates `sh3.7` as an unblocker.

### Slot pressure (a rough lower bound)

Counting pi build sessions as working while they wrote messages (gaps of 5 minutes or less merged), concurrency was 8
or more for 113 of 10,080 minutes and above 8 for 50 minutes. agy builds and long silent gates are missed, so this
undercounts. It does not match the coordinator's "8 of 8 in use" at 2026-12-18 20:37. Docket keeps no history of
`running`, so slot occupancy cannot be rebuilt from its records.

### Data gaps

- The Go mark is deleted at close, so `notices.json` is the only Go history and it starts 2026-12-13 to 12-15. Inherited
  Go uses the epic's time, not the time the child became ready.
- There is no "became ready", "entered waiting_for_slot" or "slot granted" timestamp, so Go → start mixes slot waits
  with dependencies, holds, design questions and coordinator latency.
- agy builds: 17 skills builds have no start time.
- Coordinator `--self` builds (16) have no pi session.
- Only 8 of 486 `loop.md` files across the three repos have `Stage log` lines, so stage history (including `correct`)
  cannot be measured yet. `loop.md` keeps only the latest build's fields.
- Hold files are deleted on release, so wait-target counts exist only as a live snapshot.

## 5. Now

```mermaid
flowchart LR
  Go["Owner Go mark<br/>(.git/docket/go)"] --> Q["Per-project queue<br/>ready_go_with_live:<br/>priority, then ID"]
  Q -->|held, needs_design,<br/>waiting_on_you, in_review| X["Outside the ranking"]
  Q --> C["docket capacity (per project)<br/>remaining = 8 − running (all projects)<br/>next = first 'remaining' unclaimed here"]
  C -->|first coordinator to wake| L["launch.py go"]
  FR["Fix round / resume / restart"] -->|remaining > 0,<br/>not ranked| L
  DR["Design round"] -->|remaining > 0,<br/>not ranked| L
  LR["Round into a live terminal"] -->|no capacity check| B
  SB["--self build"] -->|not counted in running| B
  L --> B["Build: Herdr ticket=ID<br/>counted while working"]
  B --> R["Report → review → PR (in_review)"]
  R -->|findings| FR
```

## What docket lacks for the desired order

Desired order: in-flight work, then unblockers, then at least one slot per project, then priority, then time since Go.

1. **In-flight work is not in the queue.** Fix rounds and resumes show as `turn_ended` or `in_review`, never as demand
   for a slot. Docket parses `Fix rounds` and round state (`loop_record.rs`) and stores `stage`, but neither feeds
   `slot_waits`.
2. **No unblocker count.** Docket needs a reverse index of `blocked_by` and hold `waits_on` across all configured repos.
   The inputs exist (`blockers.rs`, `holds.rs` resolve across repos), but nothing counts them. Stand-in hold targets now
   inflate the hold count.
3. **No cross-project queue.** `capacity` and `ready --go` read one repo, and `next` is computed per repo against a
   global `remaining`. Docket has no merged ranking, no per-project floor, and no grant or reservation that tells one
   coordinator a slot is its own.
4. **Go time is not a sort key, and its history is lost.** The sort is priority then ID (`repository.rs:512-516`). The
   Go mark is deleted at close, and there is no ready-since time.
5. **Pickup history is not recorded.** Docket records no time a ticket entered or left `waiting_for_slot`, or got a slot,
   so it cannot measure or audit allocation.
6. **Work that escapes the slot count:**
   - Design rounds are excluded from `next` and never become `waiting_for_slot` (`output.rs:426-428`), and launch
     admits them on `remaining > 0` (`launch.py:1289-1297`). Coordinators file hand-made slot holds instead.
   - A fix round sent into a live terminal skips the capacity check (`launch.py:1319`). Its turn had ended, so it was not
     counted, and it starts working again, possibly beyond the limit.
   - Coordinator `--self` builds count as building for pickup (`herdr.rs:267-279`, `:385-401`) but are never added to
     `builds`, so they are not in `running` (`herdr.rs:700-701`; `crates/docket-cli/src/capacity.rs:41`).
   - Map (wayfinder) pickups are worked live and are told not to be counted (`go-queue.md:19`).

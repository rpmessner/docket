# Report: docket-nwi.13, count everything

Branch `feat/docket-nwi.13-count-everything`, HEAD `5ccec1890874fed15cb8ca7b22e5b9b58dc82cac`. The branch includes integration tip `63717604` (#413, the grant lapse). The work is complete.

## What changed

**Core (`docket-core/src/slots/reading.rs`)**
- Every change goes through the lifecycle `docket_fsm` machine, and history lines are only ever added.
- Coordinator actions are applied in the same read as the rank: `act_on(history, seen, Action)`. The actions are `Ask { ticket, job }`, `TakeSelf { ticket }` and `Release { ticket }`. A refused action logs nothing and returns a `Refusal` with its message.
- **Interim rule removed.** The nwi.11 rule is gone: a stopped build no longer rejoins as a new start just because its terminal is gone. It waits for its coordinator's ask. Only a done build rejoins as a new job (in review, closed, or a design round whose pick is pending).
- **Finishing ask.**
  - The ask is refused unless a build exists: a logged start in the history, an open `ticket=` build terminal, or `builds/<id>/report*.md` (`doc::has_report`). The refusal reads exactly "No build exists for X; it starts as new work when granted."
  - The job joins the finishing tier and may be ranked in the same read.
  - A finishing job may wait or be granted on a ticket in review. A new start may not.
  - If the ticket already waits or holds a grant as a new start (a build from before the history existed), that job logs `left` and the finishing job joins.
- **Design rounds.**
  - A design round joins by itself when the design is missing, incomplete or not approved. It runs as job `design_round`.
  - While the owner's pick is pending, the ticket is never ranked. A stopped round whose pick is pending counts as done.
  - When a ticket needs a design round again, the stopped round ends and the new round joins by itself, without an ask.
- **`--self` builds.**
  - `TakeSelf` needs a live grant. It logs `started` with job `self`.
  - The build holds its slot with no working terminal and counts as running.
  - The slot is freed by `Release`, or when the ticket goes into review or closes.
- **Ungranted turns.** A working turn with no grant counts as running, even over the total. It is logged `started` with `ungranted: true`. Every such run is listed in `Reading.ungranted`, and `UNGRANTED = "Started without a slot grant"`.
- **Standings.** `standings(history, now)` gives where each job stands (waiting with its last logged place, granted, or a running self build). It is read with no lock and no ranking, and feeds the pickup data and `stalled`.
- **Other core changes:**
  - new `Pickup::Granted` (key `granted`, label "slot granted");
  - new `SlotWait::InLine`;
  - `Accounted::WaitingForSlot` gains an optional `place`;
  - new `stalled::account_slotted` and `board_account_slotted`. The window keeps calling `account`, so no window code changed.

**CLI**
- **New verbs** (names left to me by the brief):
  - `docket slot ask <id> fix_round|resume|step_up|after_pick`
  - `docket slot self <id>`
  - `docket slot release <id>`

  With `--json` they return `{ticket, job, state: granted|waiting|running|freed, granted, waiting}`. Refusals exit 2. With no total set, the verbs are refused.
- **`docket capacity`:**
  - `running` and `ids` include `--self` builds;
  - new `free` = total − running − every live grant (ticket Note 2), with `remaining` left as is;
  - new `ungranted[] {ticket, project, warning}`;
  - the text gains two lines: "Granted, not started: id (project), …" and "Started without a slot grant: id (project), …";
  - a granted design round with no terminal is listed in `next`.
- **`ready --go`:**
  - the pickup reads the history: `waiting_for_slot`, `granted`, or `building` for a self build;
  - `needs_design` stays while the pick is pending;
  - `why` keeps the old per-repo reason, or `in_line`;
  - `--unclaimed` keeps granted rows.
- **`stalled`:** a job waiting in the history accounts as `waiting_for_slot` with `place`, even when it is claimed or briefed (your live finding). This beats an empty account, a stopped terminal, a usage limit, and, for finishing work, an open pull. It never beats a working build, an ask or a hold.
- `skill.txt`, the catalog help and the README describe the verbs, `free`, `ungranted` and the history waits.

**Commits:** `df75513b` (core), `8e0a5916` (CLI), `da40d0cf` (README), `5ccec189` (clippy and typed test rows).

## Evidence
- **Core tests** (`crates/docket-core/tests/slot_history.rs`, 21 pass):
  - the stopped build waits for the ask (this replaces the nwi.11 interim test);
  - a no-build ask is refused with the exact copy;
  - a dotfiles fix round is granted ahead of a docket new start (why `finishing`). Sent into its live terminal, it starts on its grant;
  - a terminal, a report or a ticket in review counts as a build for the ask;
  - a held ticket gives `NotOpen`;
  - a design round joins, starts, reports (pick pending), and rejoins after a send-back;
  - a self build takes its grant, holds its slot and blocks other grants. It is freed by release (next job granted in the same read) and by review;
  - an ungranted turn over the total counts and warns;
  - standings, including a lapsed grant reading as waiting.
- **CLI end-to-end** (`crates/docket-cli/tests/slots.rs`, 24 pass; real binary, fake `hc`, sandboxed history):
  - a fix-round ask with no build exits 2 with the copy;
  - an asked fix round is granted over a new start, reads `granted` while the new start reads `waiting_for_slot`, then starts granted in its live terminal and counts in `running`;
  - a `report.md` lets a build from before the history be asked for. Its lines show `left` (new) followed by `startable`/`waiting`/`granted` (resume);
  - a self build: refused without a grant, then running 1 with `ids` = the ticket, pickup `building`, a `self` start line; release hands the slot to the next job;
  - a design round: `needs_design` before any read, then granted as `design_round` and listed in `next`; pickup `granted`; it starts and counts;
  - ungranted: two working turns over a total of 1 give running 2, free 0, both warned;
  - `free` subtracts a live grant (remaining 3, free 2);
  - your claimed, briefed ticket at place 3 is `waiting_for_slot` with place 3, not stalled;
  - map work is never ranked or logged and reads `map`.
- **Unit tests:** a pending pick is not a design round (missing, incomplete and not_approved are); the capacity text shows the "Granted, not started" and ungranted lines in order.
- **Tests updated, with reasons:**
  - `build_turns_agree_across_commands`: `next` now excludes a ticket whose build has started, because it waits for the ask. This is the interim rule's removal.
  - `review_without_terminal_agrees_across_commands`, `wayfinder_work_is_map_pickup_not_a_build_slot`, and `commands.py` `test_slot_waits_agree_across_commands` and `test_design_dispatch_across_worktrees`: `ready --go` now reads grants and history waits, and design rounds take slots. The design test now checks pickups from an empty history first, then after the capacity read: `granted` for a design round, `needs_design` while the pick is pending.
- **Final gate**, run from the main checkout after merging the integration tip:
  `timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.13 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`
  Output: `check_gate docket-nwi.13: ok` / `gates feat/docket-nwi.13-count-everything: ok`. `gates.json` records base `63717604`, tip `5ccec189` and exit 0. That one gate command is the full list of gates recorded.

## Review notes
- **Standards:**
  - Lifecycle moves go through `lifecycle::step`. Converting a new start into a finishing job uses Left and then FinishingAsked, not a new pair.
  - No `#[allow]` or `#[expect]`. Clippy is clean with warnings denied, and the lint floor and text guard pass.
  - Fixed during review: the `unwrap_or_default`/`.ok()`/`serde_json::Value` uses that clippy disallows; a struct with four bools (now an `Access` enum); two functions over 100 lines (helpers extracted).
  - Nothing open.
- **Spec:** every Acceptance line has a test (listed above). Decisions 7, 19 and 20 hold, ticket Note 1 (interim rule) and Note 2 (`free` and the grant line) are done, and there is no window change. Open: none.
- **Risk:**
  - **Wire changes:**
    - new pickup value `granted` in `ready --go`;
    - `stalled` `why: "in_line"` and `place`;
    - capacity gains `free` and `ungranted`;
    - history lines may now carry jobs `design_round`, `fix_round`/`resume`/`step_up`/`after_pick` and `self`, and a `left` line before an ask converts a new-start job.

    All additions; no fields were removed.
  - **Persistence:** the history is append-only. A self build is a running record with no terminal, so a coordinator who never releases holds the slot until the ticket goes into review or closes.
  - **Concurrency:** actions run under the same machine lock as reads.
  - **Pickups between reads:** pickups read the history with no lock, so between capacity reads they can be one read stale (for example `granted` just after a hold). The next capacity read logs `left`.

## Merge Danger (for pr.md)
- **The skills companion change must land before or with this merge.** It lives in `~/dev/utils/skills/skills/dispatch/scripts`:
  1. `go-state.py`: add `'granted'` to `PICKUPS` (line 45). Otherwise `unknown pickup` is raised as soon as any row has a live grant. Treat a granted row like unclaimed work to start.
  2. `launch.py` `check_round_pickup` (about line 1277): for a resume, fix round or step-up, allow `granted` (the asked job's grant), and also `waiting_for_slot` if the launcher should report "wait for the grant" rather than "cannot resume". Today a granted fix round on an ended terminal reads `granted`, not `turn_ended`, and is refused.
  3. Rounds, resumes and design rounds should start only from `docket capacity --json` `granted` (job kind in `job`), after `docket slot ask <id> <kind>`. That is decision 29, S1.
- **Behaviour change:** the interim restart rule is gone. A stopped build whose terminal closed does not come back as a new start; its coordinator must run `docket slot ask`. If the build predates the history, ask anyway: a report or terminal counts as a build.
- **Behaviour change:** design rounds (design missing, incomplete or not approved) now take slots by themselves and may be granted ahead of other work.
- The first capacity read after merge lists every running build in `ungranted`, because the history started at install.
- **Agent guards:** `docket slot …` is not an owner command, so no guard list change is needed. I have not checked whether pi house-guard or the Claude hook flags the new verbs.

## Remaining
None for this ticket. Discovered work, for the coordinator to file:
- The skills change above (S1).
- The window's Go queue still computes its own pickups: design rounds show "Needs design approval" there until D9 (nwi.17).
- `ready --go` rows don't carry the job kind or the expiry; consumers read them from `capacity granted[]`.

## Try it
Not user-facing in the window (CLI only; Visual change: No). No preview, walkthrough or recording.

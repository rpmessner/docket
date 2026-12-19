# Report: docket-nwi.11 — wait history and grants on read

Status: complete. Branch `feat/docket-nwi.11-slot-history`, passing HEAD `cddfc0fd` (integration tip `0f10ad63` merged in). Not pushed.

## What changed

**Core (`docket-core`)**
- `slots/history.rs` (new): `WaitLine` in the pack's shape, plus `History::read`, `History::append` and `History::lock`.
  - `WaitLine` fields: at, event, project, ticket, job, slot, place, why, go_at, ungranted.
  - The history is one JSON-lines file at `<data_dir>/docket/wait-history.jsonl`. The machine lock is `wait-history.lock` beside it.
  - Appends are a single write followed by `sync_data`, and lines are never rewritten.
  - A line that doesn't parse (a write cut short) is skipped on read. If the file doesn't end in a newline, the next append writes one first, so the cut-short fragment stays on its own line.
- `slots/reading.rs` (new): a pure `read(history, Seen) -> Reading { lines, granted, waiting }`.
  - It replays each job's state from the history and fires events through nwi.10's `lifecycle::step` machine. The step's effects become the new lines.
  - It then runs D1's `rank`. Place in line and "who is ahead" come from the rank's own order with free slots unlimited.
  - Grants last 10 minutes (`expires`). Lapsing them is nwi.12.
- `slots.rs`: serde for `JobKind` (`self` for SelfBuild), `Slot`, `Tier` and `Why`. `Why` serializes as one word: `guarantee`, `room` or the tier's name.
- `rank.rs`: a project capped at 0 gets no guarantee (owner pick A, docket-q-77502238506bfe38). The rule lives in one function, `guaranteed_under`. nwi.9's `caps_apply_after_the_guarantee` test and its proptest were updated to match.
- `jiff` now has the `serde` feature enabled. It was already in the lockfile.

**CLI (`docket capacity`)**
- `src/slots.rs` (new) is the loader.
  - It loads every configured project and refuses duplicate ticket prefixes.
  - It fills caps for every project (Notes rules 2 and 3).
  - It reads each project's pickup facts in parallel.
  - Under the machine lock (15 s wait), it takes the Herdr snapshot, reads the history, ranks, appends, and releases the lock.
- An unset total skips ranking entirely: nothing is ranked, no lines are written, and `next` is empty, as before (Notes rule 1).
- If Herdr is unavailable, nothing is granted, as before.
- If the history can't be read or saved, or the lock is busy, nothing is granted. JSON gets `slots_paused` and the text gets a line, both reading `Slots paused: history not saved (<reason>)`.
- JSON keeps every existing field. It adds `granted[]` (ticket, project, job, slot, at, expires) and `waiting[]` (ticket, project, job, place, `ahead[]`).
- `next` now lists this project's live grants that don't have a build terminal yet.
- `excluded.waiting_for_slot` counts startable tickets that have no grant.
- The test sandbox now sets `XDG_DATA_HOME` to `HOME/.local/share`, so tests can never write the owner's real history. Before this, the owner's `XDG_DATA_HOME` leaked into tests. `commands.py` setUp does the same.

**Lifecycle events written**
- startable and waiting: when a ticket becomes startable. "Startable" means its pickup is unclaimed: Go, ready, not held, not waiting on the owner, no build terminal, and the project is unparked.
- granted: when the rank gives it a slot.
- started: when the turn is seen working. `ungranted:true` is set if there was no grant.
- freed: when a running turn is no longer working.
- left: when a waiting or granted ticket is blocked, held, loses its Go, is in review, or its project is parked.
- A granted or waiting ticket whose terminal is open but not working (starting up or ended) keeps its grant.

## Evidence

- **Final gate**, run from the main checkout via closeout: `check_gate docket-nwi.11: ok`, `gates feat/docket-nwi.11-slot-history: ok`. `gates.json` records tip `cddfc0fd`, base `0f10ad63`, exit 0.
- **Acceptance**, mapped to tests:
  - Each event writes its line: core `a_new_start_logs_startable_waiting_granted_started_and_freed`, `a_wait_or_grant_that_can_no_longer_wait_logs_left`, `a_start_with_no_grant_counts_and_is_logged_ungranted`.
  - Two readers, one free slot, one grant:
    - core `two_readers_with_one_free_slot_record_one_grant` (threads with the real file lock);
    - CLI `two_readers_with_one_free_slot_record_one_grant` (two real `docket capacity` processes against a slow fake `hc`).
    - Mutation: with the lock removed, the core test fails and the CLI test fails 2 of 3 runs. The CLI race depends on timing.
  - The 2026-12-18 jam, replayed with a fake snapshot (CLI `stalled_and_ended_turns_hold_no_slot`):
    - 4 working, 2 `done` and 2 `idle` terminals give `running 4` and 4 grants.
    - 8 working give `running 8`, `remaining 0` and no grant.
  - Parking: CLI `parking_releases_a_grant_and_running_builds_still_count` (last line `left`, `running 1`) and core `parking_releases_a_grant_...`.
  - Unwritable history: CLI `an_unwritable_history_grants_nothing_and_says_so` checks the JSON message, no grant, and the file unchanged. The text line has a unit test in `capacity.rs`.
  - Never rewritten, and a cut-short last line is ignored: core `appends_never_rewrite_and_a_cut_short_last_line_is_skipped`.
  - Go clock: CLI `a_child_filed_after_its_epics_go_ranks_from_its_filing_day`. The epic's Go is moved to 2020, and the granted line's `go_at` is the child's filing day.
  - Also covered: `an_unset_total_ranks_nothing` and `projects_sharing_a_prefix_are_refused`.
- **TDD note:** I wrote the core modules before their tests. To compensate, I ran mutations, and each one failed its test:
  - lock removed;
  - newline fix removed;
  - Left branch removed;
  - `ungranted` forced false;
  - staying jobs ignored;
  - done reset removed.
- **E2E probe on this machine.** I ran the built binary from the docket main checkout against real Herdr and real config, with `XDG_DATA_HOME` pointed at a scratch folder. The real history was never touched.
  - Result in 2.0 s: total 8, guaranteed 3, shared 5, running 8, no grant, and 12 waiting jobs across docket and skills with places. 32 lines were written: 8 `started` with `ungranted` (builds already running at install) and the startable and waiting lines.
  - A second read appended nothing.
  - The probe showed nanosecond `at` values, so `at` is now whole seconds. `go_at` keeps the precision stored in the Go mark.
  - I deleted the scratch folder afterwards. `~/.local/share/docket` has no wait-history file.

## Review (code-review against d84186e2, in-session)

- **Standards:** passes fmt, clippy (pedantic, deny warnings) and the text guard.
  - The lifecycle runs through the `docket_fsm` machine.
  - No `#[allow]` and no new expectations.
- **Spec:** follows decisions 21, 24 and 28, and the ticket's Notes rules 1–3.
  - Fixed during review: if another project's records failed to read, `capacity` failed for every project. Now only the reader's own errors stop the read; the other project ranks with no work.
- **Risk** (persistence, wire, concurrency):
  - The history is append-only, read in full on every read, and never pruned. At about 100 lines a day the parse cost stays trivial for years.
  - The lock is held across the Herdr snapshot (≤ ~6 s); other readers wait up to 15 s, then pause.
  - The JSON change is additive.
  - Pickup facts (holds, questions, pulls) are read before the lock; terminals are read under it.
- **Open, not fixed:** nothing Critical or Important.

## Merge Danger

- **Interim restart rule (coordinator's option b).** A stopped build whose ticket has no build terminal at all and is unclaimed rejoins as a new start, logging startable and waiting. A stopped build whose terminal is still open and idle waits for the finishing ask. The code comment names docket-nwi.13 as the replacement. Tests: core `a_done_or_terminal_less_stopped_build_waits_again_as_a_new_job`, and `build_turns_agree_across_commands` passes unchanged.
- **Grants persist between reads.**
  - Lowering the total doesn't take a grant back (no preemption). An unstarted grant holds its slot until it starts or leaves; lapsing is nwi.12. Until nwi.12 merges, an unstarted grant never expires.
  - `ready --go` and `stalled` still use the old per-read slot pass, so they can disagree with `capacity next`. Example: after a pick, the queue shows the picked ticket unclaimed while `capacity` still lists the earlier grant. The rows switch to the new slot state in nwi.17, and dispatch switches to grants in S1.
  - Two test changes follow from this:
    - `pickup.rs` now expects the earlier grant to survive `build-limit 0`.
    - `commands.py` capacity checks now start from an empty history (`fresh_capacity`), because they pin what one read grants.
- **Unconfigured reader.** A checkout not in the owner's `repos` joins the rank as an unlisted project with a guaranteed slot. That keeps scratch and test repos working, but the rank then has one more guaranteed slot than the displayed `guaranteed`.
- **Configured project that doesn't load.** It is named by its path, keeps its guaranteed slot (lendable) and has no work.
- **Start of history.** The first read on a machine logs every running build as `started` with `ungranted:true`, because the history starts at install.

## Left open by the spec (my calls; please confirm or redirect)

- `next` excludes a live grant whose build terminal is already open (starting up), so dispatch can't start it twice. `granted[]` still lists it.
- What happens to `ahead[]` and caps:
  - `ahead[]` lists every job ahead of it on the machine, with ticket, project and job; it can be long.
  - Places ignore caps.
- Capacity text adds only the paused line. Grants appear under `Next:` as before. JSON has expiry and places, but the text has no "start by" time and no waiting list yet.
- Wording:
  - The duplicate-prefix refusal reads `A and B both use ticket prefix X; slots need one prefix per project`.
  - A busy lock reads `another docket process held the slot lock too long`.
- No Herdr flicker grace was added; it defaults to none, per the spec.

## Remaining work / discovered

- The window can't reuse the loader yet. Pickup facts and PR lookups live in the CLI (`output::Facts`, `stalled::reviews`), so nwi.17 and nwi.18 will need them moved to core first.
- These tickets now consume the history and JSON: nwi.12 (lapse, `seen`), nwi.13 (ask, design rounds, `--self`, warning), nwi.16 (notices), nwi.21 (report).

## Commits

- `f2159cd7` feat(slots): wait history and ranking on read in core
- `246ba1df` feat(capacity): rank on read across projects; granted and waiting in JSON
- `d3192045` perf(capacity): read project facts side by side; one switch for the cap-0 guarantee
- `d2877ad5` fix(slots): a project cap of 0 pauses its guarantee; whole-second history times
- `cddfc0fd` fix(capacity): one project's unreadable records no longer stop every read
- plus merges of the integration tip (`0f10ad63`)

## Gates recorded

`(cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.11 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh')` passed at HEAD `cddfc0fd`.

## Try it

No user-facing window change; there's no preview or walkthrough. To try it on the CLI without touching the real history, run this from the docket checkout:

`XDG_DATA_HOME=/tmp/slots-try ~/dev/utils/slothistory/target/debug/docket capacity --json`

You should see `granted` and `waiting` (with place and `ahead`). `/tmp/slots-try/docket/wait-history.jsonl` will hold the lines. A second run adds nothing unless something changed.

No test sessions or terminals were started; there is nothing to `hc kill`.

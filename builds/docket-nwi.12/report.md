# docket-nwi.12 report: unused grants lapse and pause their project

Branch `feat/docket-nwi.12-grant-lapse`, worktree ~/dev/utils/grantlapse.
Commits: `ab8a80fe` (the feature) and `f7fe985d` (merge of integration tip `aae8c51c`). HEAD is `f7fe985d9926b8a012ea590937414e22ab3dd0f9`. Nothing is pushed.

## What changed

- **`crates/docket-core/src/slots/pause.rs` (new).** A `docket_fsm::machine!` that tracks whether one project is paused for grants:
  - `Open | Paused + GrantLapsed => Paused`
  - `Paused + CoordinatorRead => Open / [LogSeen]`
  - `Open + CoordinatorRead` is refused (`NotPaused`), so seen is logged only once per pause.
- **`crates/docket-core/src/slots/reading.rs`.**
  - During a read, a granted job that is not working, can still wait, and is at least `GRANT_FOR` (10 min) old fires the existing lifecycle event `Granted + Lapsed => Waiting / [LogLapsed, PauseProject]`. This logs `lapsed`, puts the job back to waiting and frees its slot.
  - `PauseProject` moves the project's pause machine to Paused.
  - When replaying the history, `lapsed` lines pause a project and `seen` lines lift the pause. No new events or fields were added; `lapsed` and `seen` already existed in nwi.11's history format.
  - The paused set is now passed to `rank` (before this it was always empty), so a paused project gets neither its guaranteed slot nor a shared one. Other projects rank as usual.
  - `Seen` has a new field, `coordinator: Option<&str>`. It names the project whose coordinator is reading. If that project was paused before this read, a `seen` line is logged first and the pause is lifted. The line names the project plus the ticket and job whose lapse paused it.
  - A read with `None` (the window's) never lifts a pause.
- **`crates/docket-cli/src/slots.rs`.** `docket capacity` passes the reader's ticket prefix as `coordinator`, so a capacity read from a project's checkout counts as its coordinator reading its grants.

### Calls I made (please confirm or push back)

1. **A read only lifts a pause that existed before it.** If the paused project's own coordinator does the read in which the lapse happens, that read logs `lapsed` but not `seen`; its next read lifts the pause. Otherwise one read would log lapsed, then seen, then possibly re-grant the same job, and the pause would never take effect.
2. **A grant whose ticket can no longer wait leaves (`left`) without pausing,** even if it is also past 10 minutes. Spec decision 23 says such a grant "releases its grant at once".
3. **Clock seam.** The core seam is `Seen.now`: core tests replay 14:22 → 14:31:59 (no lapse) → 14:32 (lapse) without sleeping. The CLI binary has no clock override; the CLI test instead writes a grant dated 2026-12-19T14:22:00Z into the sandbox history and reads at real time. I didn't add an environment-variable clock override to the shipped binary.

## Evidence

- Core tests in `crates/docket-core/tests/slot_history.rs`:
  - `an_unused_grant_lapses_and_pauses_its_project_until_its_coordinator_reads` covers acceptance 1–3:
    - Granted at 14:22; nothing logged at 14:31:59; at 14:32, `lapsed` then `granted skills-2`.
    - After skills-2 runs and frees, docket gets nothing on reads by the window (`None`) or by skills.
    - Docket's own coordinator read logs `seen` then `granted docket-abc`; the next read logs no second seen.
  - `a_paused_project_gets_neither_its_guarantee_nor_a_shared_slot`
  - `a_grant_that_left_before_its_read_does_not_pause`
  - `a_seen_line_names_the_project_and_the_lapse_that_paused_it` (line shape)
- `crates/docket-core/tests/slot_pause.rs` checks the pause machine's table.
- CLI test in `crates/docket-cli/tests/slots.rs`: `an_unused_grant_lapses_and_its_project_waits_for_its_coordinators_read`. It uses the fake Herdr and two projects with a total of 1:
  - A read from pear lapses apple's 14:22 grant and grants pear.
  - Pear's build runs and ends; pear's reads don't lift apple's pause.
  - Apple's capacity read logs `seen` then `granted`, and `seen` appears exactly once.
- Mutation check: with the expiry test forced to false, the CLI test fails. With it restored, the test passes.
- Focused runs: docket-core all suites ok; `cargo test -p docket-cli --no-default-features --test slots` 15/15 ok; clippy (`CARGO_BUILD_WARNINGS=deny`) is clean on core and CLI; `scripts/guard-text.sh` ok.

## Final gate

Both runs used this command from the main checkout:

```
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.12 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

- At `ab8a80fe`: exit 0, `check_gate docket-nwi.12: ok`, `gates feat/docket-nwi.12-grant-lapse: ok`.
- After merging tip `aae8c51c`, at HEAD `f7fe985d9926b8a012ea590937414e22ab3dd0f9`: exit 0, same two lines.

Gate list recorded (one command): `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`.

## Review notes (against 775bfab0)

### Standards
- No Critical or Important findings.
- Minor: the pause machine follows AGENTS.md (one `machine!` per module, every state/event pair declared once, effects applied outside the machine, `TABLE` used in tests). Its `mermaid()` diagram is not pinned in a fixture; lifecycle's diagram is.
- Minor: `Pause` derives `Clone` but doesn't need it. I left it.
- Clippy findings fixed during the work: a dropped `Result::ok` (disallowed), more than 3 bools in a struct, `assigning_clones`, and `fs::write` in a test.

### Spec
- All three acceptance checks are met in core; checks 1 and 2 are also met at the CLI seam.
- Acceptance 3 ("a read from the window does not lift the pause") is covered only at the core seam (`coordinator: None`). The window doesn't rank slots yet, so there is no window read to test end to end. When the window starts ranking (D9/S1), it must pass `coordinator: None`.
- Unrequested work: none. No user-visible output changed: `docket capacity --json` fields are unchanged, so it doesn't say that a project is paused.

### Risk
These touch persistence (the history), a public core API, and concurrency.

- **Persistence and wire format: additive.** No new fields or events. Lines are never rewritten; the history is still appended under the machine lock.
- **Public API: `Seen` gained a public field.** I checked every place that builds one: core tests and `docket-cli/src/slots.rs`. Nothing in the window builds it.
- **Mixed binaries.** An nwi.11 binary still on the machine (an older installed window or CLI) treats `lapsed` as waiting and ignores pauses, so it could grant a paused project.
- **Merge Danger: first read after install.** Any grant already older than 10 minutes lapses at the first read and pauses its project until that project's coordinator runs `docket capacity`. The real history has one live grant now: `sk-wd5`, granted 18:04Z.
- **Build sessions lift pauses too.** A `docket capacity` run from a project's build worktree has the same prefix, so it counts as the coordinator's read and lifts the pause. This matches the brief's definition ("a capacity read from that project's checkout").
- **Slow-starting builds.** A launched build whose terminal stays idle for 10 minutes lapses, and its project is paused. When that build later starts working, it is logged as an ungranted start with a warning. This is not new risk: it follows the spec's lifecycle table.

## Remaining work / discovered
- Window ranking must pass `coordinator: None` (D9/S1).
- No notice is sent on lapse ("Slot passed on…"); that copy belongs to the window row (D9) and the notice work.
- Child sessions: none started; nothing to `hc kill`.

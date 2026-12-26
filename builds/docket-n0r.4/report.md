# docket-n0r.4 report: choose what needs your Go

Branch `feat/docket-n0r.4-go-settings` (base `ff3339fb`), passing HEAD **`4f89125e`**. Nothing pushed.

## Readiness table

For a project that follows settings. "Parent Go" = an approved epic above the ticket. Verified by `crates/docket-cli/tests/go_settings.rs`.

| Setting | Ticket | Visual change | Parent Go | Result | Why |
|---|---|---|---|---|---|
| every ticket | any | any | yes | waits | a child no longer inherits its epic's Go; only its own Go starts it |
| every ticket | any | any | no | waits | needs its own Go |
| epics | any | any | yes | ready | covered by the epic (`go_from`), as today |
| epics | any | any | no | waits | nothing starts alone |
| bugs and chores | bug or chore | no | no | ready, **started by settings** | starts alone; `started_by: "settings"` |
| bugs and chores | bug or chore | yes | no | waits | a visual bug or chore always waits |
| bugs and chores | bug or chore | any | yes | ready | the epic's Go covers it, as today |
| bugs and chores | task, feature | any | no | waits | not a bug or chore |
| settings unreadable, no last good copy | any | any | any | waits | strictest: every ticket needs its Go |
| no `follows` marker | any | any | any | unchanged | today's behaviour |

## New JSON field

`"started_by": "settings"` on `ready`, `show` and the snapshot, for a ticket that started alone. It is never written as `go`, and `go_from` is absent. The owner's `docket go` still wins and then shows `go` with `at` and no `started_by`. `Approval::Settings { started_by }` is computed in memory in `Repository::resolve_inheritance`, like inherited Go. No owner Go mark is written from settings.

History: `docket update <id> --status in_progress` on such a ticket adds the note `Started by settings, not by the owner's Go` and writes a marker file in the data folder (`started-alone/<project>/<id>`, beside but outside the guarded rule copies). While a ticket is in progress that marker keeps its type fixed: relabelling a started task to a chore does not start it, and relabelling a settings-started bug to a task does not stop it.

## Commands and output (scratch project, temporary HOME)

Script: `/var/tmp/docket-n0r.4/scratch-demo.sh`, output `/var/tmp/docket-n0r.4/demo-out.txt`. It creates scr-2 (bug), scr-3 (chore) and scr-6 (task), saves `go=bugs_and_chores` and writes the `follows` marker.

```
$ docket ready --go --json     # trimmed to the relevant fields
[{"id":"scr-2","type":"bug","status":"open","started_by":"settings", ...},
 {"id":"scr-3","type":"chore","status":"open","started_by":"settings", ...}]
$ docket show scr-2 --json
{"id":"scr-2", ... "started_by":"settings", "visual":"no"}
$ docket update scr-2 --status in_progress
## Notes
- 2026-12-26 docket: Started by settings, not by the owner's Go
```

scr-6 (task) is absent from the ready list. No real project was set to follow settings.

## Tests (`cargo test -p docket-cli --test go_settings`, 8 passed)

- `every_ticket_needs_its_own_go_even_under_an_approved_epic`
- `epics_cover_their_tickets_and_nothing_starts_alone`
- `bugs_and_chores_start_alone_unless_visual_and_the_rest_wait`
- `a_ticket_that_started_alone_keeps_the_record_in_json_and_history`
- `the_type_is_fixed_when_the_build_starts`
- `the_owners_go_still_wins_over_a_settings_start`
- `a_project_without_the_marker_behaves_as_before`
- `without_readable_settings_every_ticket_needs_its_go`

Full `cargo test --workspace` passed (exit 0) before the last two small commits; the gate below ran everything again at the final head.

## Commits

- `7fc5ec5b` feat: Approval::Settings and settings-aware readiness
- `a4e9b16d` test: the scratch-project table
- `b8096c58` refactor: read the settings once when following
- `4f89125e` fix: atomic writes and typed rows (clippy `disallowed` rules)

## Gate

Final gate at `4f89125e`: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, run through `closeout.py gate docket-n0r.4 --gate-timeout 7200 --gate '<that command>'`, result `gates feat/docket-n0r.4-go-settings: ok`. The first run failed at clippy (`std::fs::write` disallowed); fixed in `4f89125e`.

## Review notes

Standards and Spec read in-session, no subagents.
- Fixed: `read_follows` read the store twice (`b8096c58`); `fs::write` and untyped `serde_json::Value` broke the repo's clippy rules (`4f89125e`).
- The follows read sits inside `local_snapshot`, not only `load_with`. The write path reloads through `load_snapshot`, and `edit_go_locked` compares tickets, so both must see the same Settings decisions.
- Risk, not fixed, for the coordinator:
  1. `approved_by` in `remote.rs` (~254) and `remote/tickets.rs` (~174) uses `go_source(..).id`, which names the ticket itself for a Settings start. Not patched.
  2. An owner `mark_go` through the remote batch path that requires an unmarked ticket was not exercised on a Settings-started ticket.
  3. The window shows an interim "Started by settings" label with Approve and Move choices (needed to keep the matches exhaustive). n0r.5 owns the screen design.
  4. Skills' go-state and the slot ranker may need to read `started_by`; not edited (out of scope). `go_clock` in `slots/inputs.rs` uses the ticket's filing day for a Settings start.
  5. `docket settings show` still prints `follows_settings: false` until n0r.10 writes the marker.
  6. The consumer-contract warnings seen in the scratch output (dispatch launcher and guard hook declare no version) are pre-existing and unrelated.

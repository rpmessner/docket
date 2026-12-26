# docket-n0r.4 round 2 report

Branch `feat/docket-n0r.4-go-settings`, passing HEAD `15d9a38a` (one commit on top of `4f89125e`).

## What changed, per item

1. **No window change.** `crates/docket-window/src/go.rs` (`wording`) and `go/reader.rs` (label) treat `Approval::Settings` exactly like `Undecided`: label "Not decided" or none, action "Approve". A comment points at docket-n0r.5. The matches stay exhaustive.
2. **`approved_by` names nobody.** New `Repository::go_approver` returns `None` for a settings start. `remote.rs` (work rows) and `remote/tickets.rs` (ticket rows) both use it.
   Test: `a_settings_start_is_nobodys_go_in_the_remote_rows` (go rows through `remote snapshot`). The ticket-rows section is not in the CLI snapshot, so it is not asserted there. It calls the same `go_approver`.
3. **Guarded marker.** The started-alone record moved from beside the rule copies to `data/settings/started-alone/<project>/<id>` (`Store::started_alone_dir`). That sits under `<data>/docket/settings`, which `docket guard paths --json` lists under `settings`. The file's first line is now the ticket type that made it start alone, and `plan` honors a marker only if that line is `bug` or `chore`.
   Tests: `the_started_alone_record_sits_under_a_guarded_settings_path` and `a_marker_for_a_ticket_settings_never_started_keeps_nothing_going` (a marker on an open task does not make it ready, and an in-progress task with a `task` or empty marker has no `started_by`).
   Limit: a forged marker with valid content on a real bug or chore would still count, so the guard is what protects it. The content check only rejects malformed or wrong-type files.
4. **Owner Go after a settings start, remote batch path.** The `mark_go` remote arm that handled `Inherited` now also handles `Settings`, using `edit_go_locked`. Before this, a settings-started ticket fell to the waiting-list arm and was refused ("Ready work changed"), because it is not in `waiting_go`.
   Test: `the_owners_go_through_the_remote_batch_path_wins_after_a_settings_start` (`Outcome::Confirmed`, `go` recorded, `started_by` and `go_from` empty).

`follows_settings: false` and the contract warnings are untouched.

## Checks

- `cargo test -p docket-cli --test go_settings`: 12 passed. Core and window tests: passed.
- `cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Gate, run once from the main checkout root at `15d9a38a`:
  `timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.4 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`
  Output: `check_gate docket-n0r.4: ok`, `gates feat/docket-n0r.4-go-settings: ok`, exit 0.
  Recorded gate list: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, passing at `15d9a38a`.

## For the coordinator

- The skills' go-state and the slot ranker should read `started_by` (for the skills coordinator).
- An existing marker written by round 1 (no type line) is ignored after this change. This only matters on a machine that already ran a round-1 build with a project following settings. Only scratch projects did.

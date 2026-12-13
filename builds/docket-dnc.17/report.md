# docket-dnc.17 and docket-dnc.16: CLI help and empty lists

Build checks passed on `feat/docket-dnc.17-help`. The coordinator still needs to run the fresh-agent check and get Ryan's feedback. No push, PR, ticket edit or install.

- `1ed1deb8afee70e6af570fce3af8f5b9970d9fd4`: command catalogue, parser, help, agent guide, empty ticket lists and tests.
- `245017e162787b19b04ed792fa1083ec80c179e6`: compatibility fixes and regression coverage after review.

I chose a hand-written table in `crates/docket-cli/src/catalog.rs`. It supplies the command paths and option spellings, value labels and descriptions to both the parser and the help renderer. That kept the existing command-specific validation and output code, including the unusual position rules for `--json`, without new dependencies or policy changes. README.md and AGENTS.md point to the built-in guide.

## Acceptance evidence

- The first red run of `cargo test -p docket-cli --test help --locked` failed on `help` returning 2 and on the generic unknown-command error. The catalogue walk now checks every path, description, example count and option in the rendered page. `tests/help.rs` exercises both routes for all 27 command and group paths, plus bare invocation, `--help` and `help` outside a repo. It checks exit 0, stdout, empty stderr, and error exit 2 with empty stdout, usage and hints on stderr. `raedy` and `question answr` exercise scoped suggestions.
- `target/debug/docket help | wc -L` printed 68. The test caps lines at 80.
- `tests/discovery.rs::skill_workflow_in_a_fresh_checkout` reads `--skill`, creates a temporary git repo and runs ready, show, start, note, close, check, question new and wait. A separate fixture process simulates Ryan accepting. The waiter returns the recorded answer. I checked the actual JSON: id, status and answer are top-level keys, not nested under header. This scripted check does not substitute for a fresh agent.
- Linux pseudo-terminal test `empty_lists_explain_themselves_only_on_a_terminal` first saw an empty string for tree. It now verifies `No root tickets.`, `No tickets.`, `No tickets match status=closed, type=bug.` and `Nothing ready: 1 blocked, 1 in progress.` with an open epic excluded. It checks empty arrays on pipes and forced JSON on a terminal. Counts use the type filter but count across statuses; blocked means open non-epics excluded by core readiness.
- All existing command-line tests passed unchanged, including document paths, write round trips and question waits. Both installed and worktree `docket check` returned `{"valid":true,"errors":[]}`. Commit hooks passed, `git diff --check` passed and the worktree is clean.

## Review against 3fba3df9ab04cfa0972eabbaf7a9611cb650ba88

### Standards

Minor, fixed: `src/help.rs:54` used edit distance even on exact matches. It now checks exact names first. The embedded guide uses `.txt` because the staged Markdown version failed document-layout validation. No lint exceptions, policy edits, core changes or lifecycle changes. No other findings. Ready.

### Spec

Important, fixed: `src/args.rs` originally looked for a subcommand before accepting the existing `doc --next path ...` placement. The fixture reproduced exit 2. The doc group and leaf now share the flag declaration. Minor, fixed: the stage page no longer advertises a value assignment for a switch. The fresh session and Ryan's clarity judgment are not mine to assess. Ready for those checks.

### Risk

Important, fixed: the initial option scanner would have rejected literal question values beginning with two hyphens and an intervening `--json`. `src/args.rs:100,109` now separates question JSON handling from write literal handling. The safety fact is that the real subprocess preserves literal data, including a ticket title of `--help` after `--`, and still returns the requested output shape. Proof level 5, using temporary git repositories:

```text
test tests::existing_option_positions_and_literal_values_survive_help_parsing ... ok
test tests::dep_add_rm_and_cycle_rejection ... ok
test tests::skill_workflow_in_a_fresh_checkout ... ok
```

The safety hook refused a separate combined shell probe containing the dependency removal verb. I reported it and did not retry that probe. The Rust suite exercised dependency edits. Cheapest pre-merge repeat: `cargo test --locked -p docket-cli`. New PTY coverage uses util-linux `script` on Linux. Other OS terminals were not tested. No open Critical or Important findings.

## Handoff

Use `target/debug/docket` from the help checkout for Ryan and the fresh agent, not the installed binary. Give the agent an isolated fixture repo and arrange a human answer. The dashboard is outside this build. When taking the window branch's `mod ui;`, replace the `Job::Window` stub at `src/main.rs:75` with `Job::Window => ui::run(json)?,`. Implicit piped JSON already excludes the window. I did not test the separate window build.

## `docket help`

```text
docket tracks tickets, dependencies and decisions in Markdown files.

Usage: docket <command> [options]

Read
  ready                Find unblocked work in priority order.
  ls                   List tickets, including closed ones.
  show                 Read one ticket and its notes.
  tree                 Show parent and child tickets.
  graph                Show dependencies by epic.
  check                Validate tickets and document paths.

Write
  new                  Create a ticket.
  update               Change ticket fields or start work.
  note                 Append a dated note.
  close                Close a ticket with a reason.
  reopen               Return a ticket to open.
  stage                Set or clear a ticket's stage.
  dep                  Manage blockers.
  dep add              Block one ticket on another.
  dep rm               Remove a blocker.

Documents
  doc                  Find where documents belong.
  doc path             Print a build or note path.

Questions
  question             Ask Ryan for a decision.
  question new         Record a question for Ryan.
  question ls          List questions and their status.
  question show        Read a question and its history.
  question answer      Respond to a question (Ryan only).
  question evidence    Add requested evidence and reopen.
  question withdraw    Withdraw an unresolved question.
  question reopen      Reconsider an answer (Ryan only).
  question wait        Wait for a response or withdrawal.

Window
  ui                   Open the dashboard in window builds.

Start with docket ready, then docket show <id>.
Run docket help <command> or docket <command> --help for examples.
Pipes get JSON except doc path (bare path). --json forces JSON.
Use docket --version for the version. Agents: run docket --skill.
```

## `docket new --help`

```text
Create a ticket.

Usage: docket new <title> [options]

Quote a multiword title or supply --title instead. Defaults: open task,
priority 2, other fields empty. A parent gives the child a nested ID.

Options
  --title TEXT            Ticket title. Overrides a positional title.
  --body TEXT             Replace the Markdown body, including notes.
  --priority N            0 (highest) through 4 (lowest).
  --status STATUS         open, in_progress, deferred or closed
  --type TYPE             epic, feature, task, bug, decision or chore
  --kind KIND             break_fix, mapping, access, feature or internal
  --labels NAMES          Comma-separated labels.
  --related IDS           Related tickets, separated by commas.
  --blocked-by IDS        Blocking tickets, separated by commas.
  --supersedes IDS        Replaced tickets, separated by commas.
  --parent ID             Parent ticket. Use null or '' to clear.
  --discovered-from ID    Source ticket. Use null or '' to clear.
  --                      Treat remaining words as literal arguments.
  Value options also accept --name=value.
  --json                  Force JSON output for data.
  --help                  Show this page.

Examples
  docket new 'Fix search' --type bug
  docket new --title 'Index notes' --parent app-1

Output: Ticket details on a terminal; a JSON ticket when piped.
Exit: 0 success; 2 invalid arguments or failure.
```

## Final `scripts/gate.sh` output (exit 0)

```text
    Checking docket-cli v0.1.0 (/home/rpmessner/dev/utils/docket-help/crates/docket-cli)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.10s
   Compiling docket-cli v0.1.0 (/home/rpmessner/dev/utils/docket-help/crates/docket-cli)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.27s
     Running unittests src/main.rs (target/debug/build/docket-cli/8427e40521974f40/out/docket-8427e40521974f40)

running 1 test
test help::tests::every_parser_entry_has_help_examples_and_all_its_flags ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/check_parity.rs (target/debug/build/docket-cli/6b27cd0973bb17e3/out/check_parity-6b27cd0973bb17e3)

running 2 tests
test tests::all_document_kinds ... ok
test tests::registered_checks ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/discovery.rs (target/debug/build/docket-cli/fa479854c9a109b5/out/discovery-fa479854c9a109b5)

running 3 tests
test tests::existing_option_positions_and_literal_values_survive_help_parsing ... ok
test tests::empty_lists_explain_themselves_only_on_a_terminal ... ok
test tests::skill_workflow_in_a_fresh_checkout ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.02s

     Running tests/documents.rs (target/debug/build/docket-cli/1488a14763005020/out/documents-1488a14763005020)

running 7 tests
test tests::configured_prefix_overrides_inferred_prefix ... ok
test tests::piped_doc_path_is_a_bare_path_for_command_substitution ... ok
test tests::validates_tickets_and_warns_only_before_hook_cutover ... ok
test tests::foreman_fallback_is_read_only_and_local_config_wins ... ok
test tests::repository_hook_rejects_a_broken_ticket_header ... ok
test tests::checks_only_added_documents ... ok
test tests::paths_use_main_even_from_a_nested_worktree_directory ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s

     Running tests/graph.rs (target/debug/build/docket-cli/bb09c9332965e25a/out/graph-bb09c9332965e25a)

running 3 tests
test tests::labels_override_status_only_for_live_terminals ... ok
test tests::graph_without_hc ... ok
test tests::unavailable_herdr_falls_back_within_one_budget ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.26s

     Running tests/help.rs (target/debug/build/docket-cli/9033a9d3d1408db4/out/help-9033a9d3d1408db4)

running 2 tests
test tests::errors_point_to_the_relevant_page ... ok
test tests::every_command_has_both_help_routes ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running tests/questions.rs (target/debug/build/docket-cli/738b28336b1e38a6/out/questions-738b28336b1e38a6)

running 11 tests
timed out waiting for test-q-7d0e2c1d4cae50d9
test tests::competing_answers_publish_once ... ok
timed out waiting for test-q-7d0e2c1d4cae50d9
test tests::only_ryan_answers ... ok
test tests::withdrawn_is_final_and_wait_returns ... ok
test tests::worktree_uses_main_and_warns_on_missing_context ... ok
test tests::inconsistent_approval_fails_closed ... ok
test tests::sends_only_after_publication_and_notifies_on_reopen ... ok
test tests::reopening_preserves_every_answer ... ok
test tests::acceptance_is_explicit_and_bound_to_pr_until_reopened ... ok
test tests::validates_picks_and_preserves_markdown ... ok
test tests::unavailable_herdr_does_not_hold_creation ... ok
test tests::waits_through_open_and_set_aside_then_prints_other_process_answer ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.01s

     Running tests/read.rs (target/debug/build/docket-cli/862d99ecabae3309/out/read-862d99ecabae3309)

running 2 tests
test tests::show_reads_a_ticket_from_the_current_checkout_without_config ... ok
test tests::command_line_contracts ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s

     Running tests/version.rs (target/debug/build/docket-cli/f00dd5365e422577/out/version-f00dd5365e422577)

running 1 test
test tests::version_prints_package_version_and_succeeds ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/write.rs (target/debug/build/docket-cli/2d8f8081f82300df/out/write-2d8f8081f82300df)

running 12 tests
test tests::changed_snapshot_prevents_publish_and_cleans_temp_file ... ok
test tests::top_level_id_is_three_base36_digits ... ok
test tests::no_op_preserves_hand_written_header ... ok
test tests::unwritable_directory_leaves_no_partial_file ... ok
test tests::update_replaces_fields_and_normalizes_lists ... ok
test tests::child_ids_fill_gaps_and_allow_nesting ... ok
test tests::literal_values_survive_option_parsing ... ok
test tests::stage_is_optional_free_text ... ok
test tests::note_appends_inside_first_notes_section ... ok
test tests::busy_lock_and_invalid_options_do_not_change_files ... ok
test tests::close_replaces_reason_and_reopen_clears_both_fields ... ok
test tests::dep_add_rm_and_cycle_rejection ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

     Running unittests src/lib.rs (target/debug/build/docket-core/71e5208ef6fbc0d2/out/docket_core-71e5208ef6fbc0d2)

running 12 tests
test question::tests::all_pairs_and_exactly_the_spec_edges ... ok
test question::tests::change_requires_reopen_and_notification ... ok
test question::tests::no_deletion_and_every_answer_appends ... ok
test question::tests::withdrawn_is_final ... ok
test question::tests::agent_cannot_answer ... ok
test question::tests::approval_needs_current_explicit_confirm_acceptance ... ok
test question::tests::publication_precedes_notification ... ok
test repository::write::tests::big_endian_modulo_and_padding ... ok
test status::tests::every_status_can_be_set_from_every_state ... ok
test graph::layout::tests::sweep_uncrosses_independent_paths ... ok
test status::tests::local_day_can_lag_utc_after_midnight ... ok
test graph::layout::tests::routed_dags ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s

     Running tests/codec.rs (target/debug/build/docket-core/27ec36cc2a6b0f9d/out/codec-27ec36cc2a6b0f9d)

running 6 tests
test tests::corpus_round_trips_when_explicitly_requested ... ok
test tests::ids_accept_legacy_codes_but_not_invalid_children ... ok
test tests::canonical_file_is_byte_identical ... ok
test tests::prefix_is_inferred_without_configuration ... ok
test tests::natural_order_is_antisymmetric ... ok
test tests::parse_write_parse_is_stable ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s

     Running unittests src/lib.rs (target/debug/build/docket-fsm/83d4cd5db48a5be2/out/docket_fsm-83d4cd5db48a5be2)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/machine.rs (target/debug/build/docket-fsm/389714d126a16c9f/out/machine-389714d126a16c9f)

running 1 test
test tests::table_and_execution_agree_including_refusals ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/lib.rs (target/debug/build/docket-window/f1dcde3dd99c321b/out/docket_window-f1dcde3dd99c321b)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests docket_core

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests docket_fsm

running 2 tests
test crates/docket-fsm/src/lib.rs - machine (line 11) - compile fail ... ok
test crates/docket-fsm/src/lib.rs - machine (line 5) - compile fail ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

   Doc-tests docket_window

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 4 crates)
text guard ok (63 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.237s

OK
```

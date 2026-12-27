## Summary

```text
docket instruction new | outcome | stop | resume | status | pending | check
  reads and writes the [instruction ID ...] ticket notes instruct.py writes
  outcome lifecycle (docket_fsm::machine! table)
    seen -> acting -> paused | done
    paused -> seen | done  only with "lookup ..." evidence
    stop instructions use stop/resume, not outcome
  a completed resume releases the instruction:<stop id> hold once
  every write: read, validate, append under the repo write lock, read back
```

Tickets: docket-q9m.2

docket gains the instruction records instruct.py keeps in the skills dispatch scripts, so skills can call docket directly (sk-ax0.x) and the dotfiles guards can read the verbs from the contract. Existing notes are never rewritten and instruct.py is unchanged, so both read the same records during the switch. `docket contract --json` gains an additive v1 `commands` map listing each instruction verb and its flags.

- `docket-core/src/instruction.rs`: note parsing (created, stop, outcome), kinds (ordinary, stop, resume), the outcome table and its refusals, worded as instruct.py words them.
- `Repository::note_checked`: read, validate and append in one lock.
- CLI: the seven verbs; one-word `instruction outcome` still means abandon, as before.

## Evidence

- **Before:** instructions existed only through `instruct.py`; docket had no verbs for them.
- **After:** core `tests/instruction.rs` (11) and `consumer_contract::v1_lists_the_instruction_verbs`; CLI `tests/instruction_lifecycle.rs`: `an_ordinary_instruction_runs_to_done_and_leaves_pending`, `refusals_name_the_rule_and_exit_nonzero`, `a_stop_and_its_resume_run_through_the_cli`, `check_refuses_a_submission_while_a_stop_binds`, `notes_written_by_instruct_py_read_back`, `the_contract_lists_the_instruction_verbs`. On a scratch repo, `docket instruction status` and `pending --json` matched `instruct.py` in ids, kinds, statuses, order and binding. `scripts/gate.sh` passed at the pinned head.

Nothing to try by hand: nothing calls the new verbs until skills switches.

Left in skills, by design: interrupting the terminal and placing the stop's hold (Herdr effects). Refusals print as `<root>: <reason>`.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

New verbs and an additive contract map; existing instruction abandon and the v1 fixture are unchanged. Parsing is strict on the note shape, so unrelated notes are ignored.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

## Summary

```text
docket question new / docket step create
  under the checkout write lock:
    same open ask on the ticket (same kind, same trimmed fields)
      -> return it, "reused": true
    --one-ask, and a different open step or question
      -> refused, exit 2 (ask.py's words)
    --one-ask, nothing open, the ticket's pull request is open
      -> file nothing; the pull request is the ask
    a new ask on a ticket with an owner hold
      -> file it and release the hold
    otherwise -> file a new record
```

Tickets: docket-q9m.1

docket gains the rule `ask.py` keeps in the skills dispatch scripts, so the skills switch (sk-ax0.1) can call docket directly and then delete ask.py. Reuse is on by default; the one-ask-per-ticket rule is opt-in with `--one-ask`, because other callers (design and review questions) file more than one question on a ticket. `docket contract --json` lists the `reused` field and the `--one-ask` flags for the dotfiles guards (dot-uef.1).

- `docket-core/src/ask.rs`: matching and the decision; `Questions::file_or_reuse` and `Steps::file_or_reuse` read, decide and write in one lock, waiting up to 20 s for it so a second filer at the same moment sees the first record.
- The open pull request comes from the same forge listing `docket stalled` uses.

## Evidence

- **Before:** filing the same ask twice made two records; nothing in docket refused a second, different ask.
- **After (`crates/docket-cli/tests/steps.rs`):** `the_same_step_ask_is_reused_and_a_different_one_files_a_new_one`, `the_same_question_is_reused_by_kind_title_and_ask`, `two_processes_filing_the_same_ask_make_one_record`, `a_new_ask_replaces_the_owner_hold`, `copy_and_run_steps_need_a_named_machine`, `one_ask_refuses_a_different_open_ask_and_reuses_the_same_one`, `one_ask_refuses_a_different_open_question_and_reuses_the_same_one`, `one_ask_treats_an_open_pull_request_as_the_ask`, `one_ask_is_refused_when_the_pull_request_read_fails`; contract test `contract_lists_the_ask_filing_verbs_and_the_reused_field`; unit tests in `ask.rs`. `scripts/gate.sh` passed at the pinned head.

Nothing to try by hand: nothing calls the new behaviour until skills switches.

Differences from ask.py, kept on purpose: an owner-hold step doesn't count as a conflicting ask (the new ask releases the hold); with `--supersedes`, `--one-ask` still sees the old open question as a conflict.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

`reused` appears only when true, so existing JSON is unchanged. Filing now waits up to 20 s for the checkout lock in place of failing at once. With `--one-ask`, the pull request read (up to 12 s) runs while the lock is held, so other docket writes can wait that long; only that path does it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

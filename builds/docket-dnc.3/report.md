# docket-dnc.3 — write tickets and docket-fsm

Ready for coordinator review. Branch `feat/docket-dnc.3-write-tickets` is clean at `b2f7312a9f9adc78cac0d2ff97b02390e5d0b5a2`. No push, PR, ticket edits or protected changes. All six commit hooks passed.

## Changed

- `f12ddde`: dependency-free `docket-fsm` macro, table, Mermaid and compile-fail tests.
- `4c27cf3`: ticket machine, local calendar dates and usage note in AGENTS.md.
- `e60bbeb`: checked atomic writes and stage set/show/clear.
- `ce50f71`: ID allocation and new/update.
- `ccbb7be`: close, reopen, note and dep.
- `b2f7312`: literal option-like text and conflict/no-op regression tests.

Per coordinator clarification, `deferred` remains readable and writable. Only `parked` is dropped. Top-level new uses the merged prefix inference; no config reader added. Empty or mixed-prefix checkouts have no inferred prefix. Coordinate the dnc.4 merge for `Ticket.stage: Option<String>`, codec and prefix config.

## Acceptance evidence

1. The canonical fixture passed. I copied the tickets directories from all eight registered repos into separate temporary git checkouts and ran `python3 crates/docket-core/tests/corpus.py <scratch repos...>`. Independent Foreman oracle: 973 files, 877 canonical. Rust: **877 byte-identical**, 96 noncanonical stable on reprint. No live ticket writes.
2. `DOCKET_COMPARE_FOREMAN=1 cargo test -p docket-cli --test write -- --test-threads=2`: **12 passed, 0 failed**. Paired scratch repos compared file bytes after new (gap reuse and nested child), update, note (new/existing section), close, re-close, reopen including from open, dep add/rm. No differing bytes for those commands. Top-level new differs by design in the random ID; compared after replacing just that ID and checked the prefix and three lowercase base36 digits. Unit cases cover big-endian decoding, padding and modulus wrap. Dates compared with TZ=UTC; production uses local time. A fixed instant gave Dec 13 UTC vs Dec 12 at UTC−05. CLI probes with Pacific/Kiritimati and Pacific/Honolulu wrote Dec 13 and Dec 12 respectively.
3. Unwritable tickets directory: nonzero exit, original bytes preserved, no temporary file left, retry succeeded. Busy lock, conflicting snapshot, invalid options, invalid graph and no-op tests passed.
4. Stage is the sole added optional key; JSON and terminal show support. Quoted text survived show and clear restored the original bytes. Foreman has no stage command and rejects this key, so there is no Foreman parity claim for stage.
5. All 16 status pairs checked against expected destinations, effects and table entries. Foreman allows all 16; no refused ticket pair. A second machine exercises two transitions and two named refusals, table agreement and Mermaid. Missing pairs fail exhaustive matching (E0004); a const assertion checks expanded pair count against states × events (E0080). With exhaustiveness this rejects duplicates without a lint change. Both compile-fail doctests passed.

## Review against a68cecf910afca1ca3ea192a0d9fe86ec29d78c4

### Standards

No open findings. One module per verb, core independent of CLI, effects applied outside step. No lint relaxations. `git diff --check` clean.

### Spec

Important, fixed in b2f7312: the old read-filter splitter and clear handling misinterpreted literal stage text after `--`. Reproduced with `--status=closed` and `--clear`. Added regression coverage and allowed Markdown bodies beginning with `---`. No open findings. Config handling and checker warnings belong to dnc.4.

### Risk

Important test gap fixed in b2f7312: verified stale snapshots do not replace concurrent edits and no-op updates preserve handwritten headers. `changed_snapshot_prevents_publish_and_cleans_temp_file ... ok`; `busy_lock_and_invalid_options_do_not_change_files ... ok`; `unwritable_directory_leaves_no_partial_file ... ok`. The writer takes Foreman's per-worktree lock before allocation, validates the edited graph, syncs a same-directory temporary file, rechecks source bytes and publishes with rename or no-clobber for new files. Residual limitation: a non-cooperating external editor can race between the final comparison and rename (`crates/docket-core/src/repository/write.rs:127-134`). No fault injection for power loss or process death; a crash may leave a stale lock. No open Critical or Important findings.

## Final gate

`scripts/gate.sh` exited 0 after review fixes. Format and Clippy clean. Rust: 2 read, 1 version, 12 write, 3 core unit, 6 codec, 1 FSM integration and 2 compile-fail doctests passed; zero failed. The live Foreman and corpus checks above were separate opt-in runs.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 4 crates)
text guard ok (25 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.240s

OK
```

Remaining: coordinator merge, rerun gate and opt-in parity after resolving shared files, and ticket close after verification.

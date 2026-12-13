# docket-dnc.23: tests caught 477 of 498 viable mutants (95.78%)

The earlier docket-dnc.11 lists had 81 misses and 4 timeouts. They do not give the old total or caught count. The final run on `test/docket-dnc.23-mutants` at `0e1bb28` found 564 mutants: 477 caught, 17 missed, 4 timed out, 66 unviable. The rate counts timeouts against coverage. No product bugs found or product changes made.

Ran `cargo mutants -p docket-core --test-package docket-core --test-package docket-cli -j 4 --no-shuffle --output target/final`. Exit 3 reflects the timeouts. Counts match `target/final/mutants.out/outcomes.json`. Discarded an earlier run with TMPDIR under target: Git discovered the enclosing checkout, causing unrelated test failures. Keep TMPDIR outside Git and only put the output under target.

## Tests and commits

- `aa7cdff` — codec and ticket (3): decision/chore types, ISO widths and month ends, mixed digit/letter ordering. Repository write (1): refuse bare references that become YAML null. CLI documents (5): check warnings and suggestions, glob depth, round scans, note validation, registry overrides, checkout discovery, inferred prefixes and config read failures.
- `79ecea4` — question record and store (4): invalid drafts, evidence and notifications, duplicate picks and active-first ordering, malformed IDs and records that disagree with history.
- `424251e` — graph, dashboard and layout (3): open projects first, exactly three recent completions, isolate placement, bend tracks and drawer filesystem errors.
- `0e1bb28` — isolate the registry test from enclosing checkouts with Git's discovery ceiling.

## All 17 misses

Paths relative to `crates/docket-core/src`.

| Site | Mutation | Why it survived |
| --- | --- | --- |
| check.rs:203:24 | `all` guard → false, true (2) | No document enumeration failure tested in both modes. A Git error should fail `--all` but only warn in staged mode. |
| config.rs:156:21 | `root != main` guard → true | Equivalent on stable files: when both paths are the same, the extra lookup repeats the same missing config read. |
| graph.rs:116:33,41 | `&&` → `\|\|`, `==` → `!=` (2) | No drawer fixture distinguishing files inside `evidence/` from files inside another directory. |
| graph/layout.rs:120:39,52,65,78 | first `<` → `<=`; first `>` → `>=`; second `>` → `==` or `>=`; second `<` → `==`, `>` or `<=` (7) | These count shared endpoints or miscount reverse inversions. The tested graphs do not select a different observable row order or routing under these scores. Not proven equivalent. |
| graph/layout.rs:160:26 | `<` → `<=` | No equal-score sweep with a different visible layout checks that the first best arrangement wins. |
| repository/write.rs:9:43 | `%` → `+` | Adding 36³ preserves the three low base-36 digits unless u32 overflows. Random draws cannot reliably exercise that boundary. |
| repository/write.rs:42:62,57,65 | `&&` → `\|\|`, `==` → `!=`, delete `!` (3) | Only the 46,656 occupied-code threshold exposes the count difference. No full-namespace filesystem fixture. |

## All four timeouts

- `ticket.rs:111:35` guard → true: on two nondigits neither iterator advances.
- `ticket.rs:137:5` digit_run → empty or `xyzzy` (2): equal constants consume neither digit run, so comparison repeats.
- `repository/write.rs:9:5` code → `xyzzy`: after the first allocation every retry collides.

## Verification

`docket check` valid, `git diff --check` clean, worktree clean. `scripts/gate.sh` exited 0:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 5 crates)
text guard ok (124 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.206s

OK
```

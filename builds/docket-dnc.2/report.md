# docket-dnc.2 build report

The agreed read-command scope is complete and ready for coordinator verification. The local-date fix and its old/new test moved to dnc.3 by explicit coordinator decision. They are not claimed complete here.

Branch: `feat/docket-dnc.2-read-tickets` in `/home/rpmessner/dev/utils/docket-read`.
Final commit: `69378a1e088be01c13f9cd801bd5680de5079459`. Worktree clean. No push, PR, merge, ticket edits, child agents, or Herdr service changes.

## Changes

- `docket-core` provides the ticket model, YAML frontmatter reader, typed field and graph validation, canonical printer, checkout discovery, prefix inference, natural sorting, ready selection, and parent-based trees.
- `docket-cli` implements `show`, `ls`, `ready`, and `tree`. Piped output is JSON. Terminal output is readable text, with `--json` to force JSON. Filters support both `--status closed` and `--status=closed` forms.
- Reads reject invalid UTF-8, unknown or duplicate keys, invalid field types and dates, filename/id mismatches, symlink tickets or directories, missing graph references, cycles, and an epic blocking its descendant. Any bad ticket prevents partial results.
- The printer returns a string. This build adds no write command and rewrites no ticket file.

Commits, in order:

| Commit | Change |
| --- | --- |
| `f959d3f` | Add Zlib to the licence allow-list, with Ryan's approval |
| `c478097` | Core, commands, fixtures, properties, and differential tools |
| `fd2b0c1` | Preserve failure when stderr is closed; add YAML regression coverage |
| `69378a1` | Accept equals-style filters |

The coordinator relayed Ryan's approval for YAML parsing and the one-line Zlib addition on 2026-12-12. The reader uses yaml-rust2 0.11.1; the canonical printer is hand-written. No other protected configuration changed. Every commit hook passed without bypasses.

## Acceptance evidence

| Ticket acceptance | Result |
| --- | --- |
| Differential over every existing ticket | PASS: 973 tickets in 8 registered main checkouts. Every `show` and every rooted `tree` compared, plus `ls`, `ready`, and complete `tree` for each repo. |
| Each quirk fix has an old/new test | PASS for natural order, closed-parent ready exclusion, and hold rejection. The same three tests fail against foreman and pass against docket. Local dates explicitly moved to dnc.3. |
| Parse, write, parse property | PASS: generated Unicode titles, labels, and bodies round-trip through the public codec. A deliberate constant-title mutation failed this test. |
| Release reads below 30 ms | PASS: all four commands measured on the 419-ticket repo. Maximum observed docket time was 7.302 ms. |
| No docket.toml required; infer prefix | PASS: fixture repositories have no config. A core fixture test checks `Repository::prefix() == Some("test")`. |

Additional round-trip check: an independent Python printer uses foreman's decoded facts to identify canonical inputs. The Rust codec preserved all **877 canonical files byte for byte**. The other **96 files** also passed parse/print/parse and canonical-print stability. No files were rewritten.

The gate runs 9 Rust test functions, including the wrapper that runs 17 command-line tests. Two Rust tests use proptest. The corpus test is dormant unless its explicit environment variables are supplied. The default gate needs neither foreman nor machine ticket repositories.

## Differential results

| Main checkout | Tickets | Result |
| --- | ---: | --- |
| form-engine | 51 | PASS |
| foreman | 216 | PASS |
| skills | 59 | PASS |
| dotfiles | 83 | PASS |
| we_go_next_dev | 118 | PASS |
| wow-addons | 12 | PASS |
| ui-o-matic | 419 | PASS |
| docket | 15 | PASS |
| Total | 973 | PASS |

All observed corpus differences are approved fixes:

- Collections use natural id order instead of bytewise order.
- `ready` omits `wow-130`, `wow-134`, `wow-135`, `wow-136`, and `wow-137`, whose parents are closed.

The runner hashes each repo's ticket files before and after its comparisons. No repo changed during its own check. An earlier round-trip run counted 972 files; a new docket ticket brought the final differential and final round-trip runs to 973.

Final command, from this checkout:

```sh
command /usr/sbin/mise exec -- cargo build --release --locked
python3 crates/docket-cli/tests/differential.py "$PWD/target/release/docket"
```

This is an explicit test, not part of the default gate. It reads foreman's config and registered main checkouts, and uses only foreman's read verbs. Full result: `evidence/docket-complete-parity.log`.

Round-trip command:

```sh
command /usr/sbin/mise exec -- python3 crates/docket-core/tests/corpus.py \
  /home/rpmessner/dev/music/form-engine \
  /home/rpmessner/dev/utils/foreman \
  /home/rpmessner/dev/utils/skills \
  /home/rpmessner/dev/dotfiles \
  /home/rpmessner/dev/games/wow-addons/we_go_next_dev \
  /home/rpmessner/dev/games/wow-addons \
  /home/rpmessner/dev/games/wow-addons/ui-o-matic \
  /home/rpmessner/dev/utils/docket
```

Full result: `evidence/docket-final-roundtrip.log`.

## Timing

The differential script measures 31 warm-filesystem invocations of each command with `time.perf_counter_ns`, including process startup and JSON serialization to `/dev/null`. Both tools use the same checkout and command. These are measurements on this machine, not cold-cache guarantees.

| Command, with --json | Docket median ms | Docket maximum ms | Foreman median ms |
| --- | ---: | ---: | ---: |
| `ls` | 6.392 | 7.302 | 401.910 |
| `ready` | 5.933 | 6.930 | 401.591 |
| `tree` | 6.605 | 6.998 | 419.376 |
| `show wow-00qn` | 5.515 | 6.243 | 402.002 |

An initial tree implementation repeatedly sorted the full collection and took about 42 ms. Sorting once reduced the final measured median to 6.605 ms.

Toolchain: Rust 1.100.1, cargo-deny 0.22.3. Release binary SHA-256:

```text
003b0bba4f34221405c388b1b9fc83889921e3578cca0ebc0a71296c375842cb
```

## YAML compatibility and corpus shapes

The final 973-file scan found:

| Variant | Count |
| --- | ---: |
| Bare null fields | 2348 field occurrences |
| Bare flow-list label | 1, `dot-om7`: `labels: [omarchy]` |
| Block lists | 0 |
| Empty parent values | 0 |
| YAML comments | 0 |
| Folded or literal scalars | 0 |
| Quoted dates | 0 |
| CRLF files | 0 |

Quoted `#` characters inside strings were not counted as comments. See `evidence/corpus-shapes-final.log`.

Synthetic probes checked CRLF, empty parents, block lists, comments, folded and literal scalars, single quotes, optional null kind, kind values, and alternate integer spellings against foreman. All thirteen cases matched. The fixture suite retains coverage beyond the corpus's canonical syntax.

One **approved difference outside the corpus** remains: docket resolves YAML aliases normally. Foreman rejects a list alias used for `supersedes`. The coordinator approved normal alias support rather than emulating that bug, and a permanent CLI test covers it. The reader is therefore not the initially proposed strict hand-written subset reader.

The hold state is rejected, not mapped. Its obsolete keys are also rejected. Existing stored date strings are preserved; no clock or unused date helper was added.

## Test and review history

Evidence in `evidence/` includes:

- `docket-read-red.log`: initial `show` test failed because only `--version` existed.
- `docket-quirks-red.log`: bytewise sorting and closed-parent ready behaviour failed the new assertions before their fixes.
- `docket-foreman-quirks.log`: all three quirk assertions fail against the old tool. `docket-final-quirks.log` records them passing against docket.
- `docket-codec-mutation.log`: a constant-title mutation failed the round-trip property. The mutation was removed.
- `docket-cycle-red.log`: a descendant of a parent cycle hung before the ancestor-loop fix.
- `docket-argv-red.log`: non-UTF-8 arguments panicked before conversion to a usage error.
- `docket-error-exit-red.log`: a closed stderr pipe incorrectly produced exit 0 before the review fix.
- `docket-equals-red.log` and `docket-equals-reference.log`: equals filters failed in docket and passed in foreman before the fix.
- `commands-final.log`: all 17 fixture CLI tests pass on the final release binary, including PTY output selection.

Review against `0d7fdbabf4add023761ccc58cd404f1cfc4e211b` ran in this session, sequentially. Full review: `review.md`.

- Standards: no open Critical or Important findings. No lint exceptions. Layer boundaries and allowed dependency rules hold.
- Spec: two Important findings fixed: failure status with closed stderr, and equals-style filters. Both have subprocess regressions.
- Risk: no open Critical or Important findings. Corpus parity, independent canonical checks, unchanged file hashes, and YAML probes provide executable evidence. The alias difference has explicit approval.

## Remaining work and limits

- dnc.3 owns local-date generation and its old/new test, ticket transitions, write commands, and stage. These were not implemented here.
- No user repo config, `--all`, docket.toml reader, or foreman-config integration was added to production code. Current-checkout discovery and prefix inference are sufficient for these verbs. The differential tool alone reads foreman's registry.
- Empty or mixed-prefix repositories have no inferred prefix. Reads still work; no arbitrary prefix is selected.
- No Windows or macOS execution was verified. POSIX-only fixture checks are skipped on other platforms.
- Pathological YAML expansion and extremely deep valid parent chains were not stress-tested. Tree construction and serialization remain recursive. Reads do not promise an atomic snapshot across concurrent edits.
- Future writers must validate caller-mutated public ticket values before publication. The current printer is not a write transaction.

## Final gate

`scripts/gate.sh` passed again after all commits and review fixes, exit 0. Complete output is in `evidence/docket-handoff-gate.log`.

```text
test result: ok. 2 passed; 0 failed; 0 ignored
test result: ok. 1 passed; 0 failed; 0 ignored
test result: ok. 6 passed; 0 failed; 0 ignored
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 3 crates)
text guard ok (9 tests, 0 expectations)
.........
Ran 9 tests in 0.228s
OK
```

No remaining work in the agreed read-command scope. Publication and ticket closure remain with the coordinator.

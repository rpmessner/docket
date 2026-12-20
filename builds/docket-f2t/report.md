# docket-f2t: Adopt Foreman's project registry

## What changed

`docket registry adopt` copies `foreman.toml` to `projects.toml` and `foreman.local.toml` to `projects.local.toml` when the sources exist. It reports the source and destination names for each copy or skip. Terminal output is text. Piped output and `--json` use `copied` and `skipped` lists. With neither source present, the command reports that explicitly and creates nothing.

Adoption uses `docket_platform::foreman_registry_source_dir`, so `docket-m5x` can remove `legacy_registry_dir` and the fallback reader without breaking adoption. The fallback looks in the same folder as before. Adoption does not parse or rewrite Foreman's files. Each destination is published separately without replacing a file or symlink that is already there.

## Evidence

- The real CLI integration test first failed with `unknown command 'registry'`. The empty-source test then failed because the JSON had no message. An overwrite mutation also failed the regression test: the destination contained `# from Foreman` instead of `# already in Docket`.
- `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-cli -p docket-platform --locked --test help --test registry --test boundary --test directories` passed 18 tests. The registry tests cover both sources, only the shared source, neither source, an existing destination, and a rerun. After adoption, `docket doc path` resolves the prefix from the copied local override without the Foreman notice.
- A Linux pseudo-terminal run of the built binary printed `Copied foreman.toml to projects.toml.` and the equivalent local-file line. On a rerun it reported both skips. The probe verified unchanged source bytes, preserved CRLF, and confirmed that a dangling destination symlink was left untouched.
- `docket check` reported `valid: true` and no errors. The warnings concerned existing branch metadata and other tickets. The feature diff passes `git diff fe67aacf...HEAD --check`.

## Review notes

### Standards

Ready. Fixed the catalog route coverage, strict test lints, the root help fixture, and the platform boundary finding. The root help still fits in 29 lines. The Foreman path lookup now lives in `docket-platform`; CLI code uses the helper. No open findings in the feature diff. The pinned brief base predates five integration merges. Its wider diff includes unrelated trailing whitespace in `builds/docket-6wr/brief-r3.md:84`, which this build did not change.

### Spec

Ready. Uses the actual Foreman source names confirmed by the coordinator, reports both file names, and leaves the registry read behavior and Foreman's files alone. No change to the window. `work_mac` and its real files were not touched.

### Risk

Ready. An existing destination remains untouched. Proof level 4: the CLI test asserts the original bytes after a skip and the terminal probe verifies a dangling symlink still points to an absent file. If another process creates the destination between the existence check and publication, the pinned `tempfile` implementation uses a no-replace rename or a hard link that fails if the path exists. A filesystem error can stop the command after the first file has copied. A rerun can fill the remaining destination without replacing the first.

## Commits and final gate

Feature commits: `c936a3f7`, `3f21bcc3`, `80b9e961`, `c57b8e8e`. Integration merge: `c2b08ae3`. Passing HEAD: `c57b8e8e0c68d1f57915c6d163e1c316173a7e76`.

From the main checkout:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-f2t --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The gate runner exited 0 and printed `check_gate docket-f2t: ok` and `gates feat/docket-f2t-registry-adopt: ok`. `builds/docket-f2t/gates.json` records the exact gate command and passing HEAD. The first two full runs caught the stale help fixture and the platform boundary violation. Both fixes passed the targeted tests and the final gate.

The worktree contains integration tip `fe67aacfd97a59be2a02c00d1f3da70fb4861f0d`. Integration moved during gating to `7eb28887a86cc6be8c6372b81724dcc1fb1d6542`, which the receipt lists as the tracking ref, not as a merged ancestor. Per the coordinator's instruction, leave that merge to publish.

Command terminals `t3d4`, `t3dg`, `t3dj`, `t3dp`, `t3fb`, and `t3fq` have exited. No child agents, previews, or scratch windows started. No push, PR, ticket status change, or merge into integration.

## Try it

With the updated CLI on a machine that has a Foreman registry, run `docket registry adopt --help`, then `docket registry adopt`. Expect one `Copied` line per new file. Run it again and expect `Skipped` lines for those files. If you want to inspect the machine-readable result, add `--json`.

This is a local CLI command. There is no preview unit, URL, database, or browser walkthrough.

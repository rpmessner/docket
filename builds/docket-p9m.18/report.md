# docket-p9m.18 build report

## What changed

- `crates/docket-core/src/pull/carry/git.rs`: the object lookup, cached base lookup and scratch Git commands all set `GIT_CONFIG_NOSYSTEM=1` and `GIT_ATTR_NOSYSTEM=1`. The scratch merge still uses an empty global config and `core.attributesFile`, and reads no repository attributes. Carry rules and verdict formats are unchanged.
- `crates/docket-core/tests/carry.rs`: replayed the evidence fixture using Bubblewrap to place `a.txt merge=union` at Git's real system attributes path in a private `/etc`. Ordinary `git merge` must succeed there; the real carry verdict must nevertheless return `Stale`, with `NoCarry::Conflict` from the carry check. No host config was changed.

## Evidence

- **Red (t3b4, exit 101):** `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-core --test carry --locked carry::a_system_attribute_does_not_make_a_default_conflict_carry -- --exact`. The fixture merge succeeded; the verdict assertion got `Ok(Carried { ... })` instead of `Err(Stale)`.
- **Green (t3bc, exit 0):** `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-core --test carry --locked`. All 14 passed, including the two verdict assertions in the sandbox and the existing repository-attribute and linked-checkout cases. Focused carry Clippy also passed.
- `docket check` in the ticket checkout: `valid: true`, no errors, unrelated existing warnings.

## Review notes

- **Standards — Ready.** The first gate flagged print macros and lossy UTF-8 decoding in the new test diagnostic. Replaced both with the repo's writer pattern and strict decoding, then reran focused checks and the full gate. No open findings.
- **Spec — Ready.** The test reaches `Store::merge_verdict`, uses Git's actual system attributes, and fails for the ticket's exact reason before the fix. The patch changes only carry's Git environment; no change to carry ordering or default merge semantics. No open findings.
- **Risk — Ready.** The same carry suite proves the system-attribute merge no longer carries while clean merges, merge chains and linked checkout reads still work (level 4: executable integration tests). No shared settings or persisted records change. Deliberate limit: the system-attributes regression runs on Linux with Bubblewrap; non-Linux and Linux without Bubblewrap do not exercise that fixture. No live GitHub merge was attempted.

## Commits and final gate

- Fix: `1aa3e531935395ca31a1503bb21234405b1653ff`
- Test diagnostics / passing HEAD: `161a796ab7656e43b9c7fe9eb59b1e751ffcafcd`
- Fetched and merged the integration tip before the final gate (`Already up to date` at `793ad20291e89ba9098e58b966c2a83f140f1ef5`); remote still pointed there after the gate.

Exact final command from the main checkout:

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.18 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Exact post-commit gate record command (confirmed the same receipt):

```sh
(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.18 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh')
```

Final output, exit 0 (`builds/docket-p9m.18/gates.json` records the passing HEAD):

```text
check_gate docket-p9m.18: ok
gates feat/docket-p9m.18-carry-git-env: ok
```

No implementation work remains. No preview, browser checks, or agent test sessions. Command terminals t3b4, t3b6, t3b8, t3bc and t3bd have exited. Branch is clean and unpublished.

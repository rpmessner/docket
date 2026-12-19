# docket-vkc report, round 2: failed 1Password reads are asked again

Branch `feat/docket-vkc-jev-1password`, passing HEAD `21dc96ab` (the integration tip `775bfab0` is merged in). Complete. Nothing pushed, no PR.

## What changed

Only the cache decision changed in this round.

- **Successful key reads are kept for the process**, as before (`OP_KEYS`, in `crates/docket-core/src/jev.rs`).
- **Failed reads are no longer kept globally.** A later action in the same process asks `op` again.
- **Within one action, `op` is asked at most once.** `Settings` keeps its own `OnceCell` (`op_read`), so `after_write`'s `jev()` and `refresh`'s `has_key()` share one read, success or failure. Without this, a locked 1Password would be asked twice per action.

The round-1 commit is `9bbefb2e fix: 1Password key failures are asked again by later actions`.

## Settings for the owner's step

```toml
[jev]
projects = ["docket", "sk", "dot"]
key_ref = "op://<vault>/<item>/<field>"   # instead of key_file; set one, not both
```

`key_file` is unchanged. Owner-step wording is yours to do, as the brief says.

## Evidence

- New CLI test `a_failed_read_is_asked_again_by_a_later_action_and_scores_once`:
  - `go` runs with `op` exiting 1. Go succeeds, nothing is sent.
  - The fake `op` is replaced with a working one, then `check` runs. Exactly one request is sent, and the ticket is scored `large`.
- `cargo test -p docket-core --test jev`: 13 passed.
- `cargo test -p docket-cli --test jev`: 11 passed (includes the new test).
- Clippy on `docket-core`, `docket-cli` (no-default-features, all targets) and `docket-platform` (client): clean. `cargo fmt --all` applied.
- Final gate, run from `~/dev/utils/docket` without the outer flock, at `21dc96ab`:

```
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-vkc --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Output:

```
check_gate docket-vkc: ok
gates feat/docket-vkc-jev-1password: ok
```

The gate was run at `2b74f7e5` and at `21dc96ab` too, after each integration merge. The last one is the passing HEAD. The gate command is the only listed gate, and `closeout.py gate` recorded it at this HEAD, so no separate post-commit gate recording was needed.

## Review notes

**Standards.** Clippy and fmt are clean. The new `op_read` field is `serde(skip)`, so it stays out of settings parsing. Its doc comment explains why it exists.

**Spec.** The round's requirement is covered: a failed read is retried by a later action, and a successful one is kept for the process. Other spec points from round 1 are unchanged.

**Risk.**
- Secrets: unchanged. The key is never in stderr, records, or `Debug`.
- Concurrency: `OP_KEYS` is a `Mutex`. A poisoned lock means "no key", so nothing is sent.
- A `Settings` is now not `Sync` (because of `OnceCell`). It is built and used inside one thread per action, so this is fine today. A future move to shared `Settings` across threads would need a different cell.

**Unverified.**
- The new test does not prove the in-process case. Each CLI action is its own process, so the old global-failure cache would also pass it. The window's repeated-action case is covered by reading the code and by the per-`Settings` memo, not by a test. A real test would need `op` on PATH inside one process, and the crate's tests avoid process-env mutation.
- No live 1Password call. The owner's live check is still needed.

## Remaining

- Owner step (yours): add `key_ref` as an alternative to `key_file`.
- Live check after install: unlock 1Password, approve a ticket in an opted-in project, and run `docket score <id>`.

## Commits

- `9bbefb2e` fix: 1Password key failures are asked again by later actions
- Merges of the integration tip: `2b74f7e5`, then `21dc96ab` (`775bfab0` is the tip merged last)

## Try it

Not user-facing (Visual change: No). No preview, walkthrough or recording.

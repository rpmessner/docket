# docket-vkc report: Jev key from 1Password

Branch `feat/docket-vkc-jev-1password`, passing HEAD `258dd512` (after merging the integration tip `41e73bb4`). Complete, not partial. Nothing pushed, no PR.

## What changed

- **Settings (`[jev]`, `docket_core::jev::Settings`)**
  - New `key_ref`: a 1Password secret reference (`op://vault/item/field`). Only the reference is stored, never the key.
  - Setting both `key_ref` and `key_file` is refused by `Settings::parse` as an error: `[jev] set key_ref or key_file, not both`. Nothing is read or sent.
  - A `key_ref` that does not start with `op://` is refused: `[jev] key_ref must be an op:// secret reference`.
- **Platform `docket_platform::op::read_secret`** (`crates/docket-platform/src/op.rs`)
  - Runs `op read --no-newline <ref>` with no `--account` or session flags. Desktop app integration only.
  - stdin is null. stdout carries the secret. stderr is dropped, so nothing `op` prints can reach docket's output.
  - Killed at the deadline. Non-zero exit, missing `op`, or non-UTF-8 output is an error with no content from stdout or stderr in the message.
- **Shared bounded wait** (`crates/docket-platform/src/bounded.rs`): the poll-and-kill loop moved out of `https.rs` so curl and `op` share it. Behaviour of `https.rs` is unchanged.
- **Key resolution (`crates/docket-core/src/jev.rs`)**
  - Resolved lazily, only when the repository's prefix is opted in. `after_write` checks `Settings::opted_in(root)` before touching the key, so `op` never runs from an unopted repo or from a `docket` action elsewhere.
  - Read at most once per process per reference, via a process-wide cache. A failed read is also remembered for the process, so a later unlock needs a restart (see Remaining).
  - The request's deadline is `5 s - time this call spent reading the key`, so op plus the Jev request fits in the 5 s Jev budget. Cache hits count as zero.
  - The key stays out of `Debug` output and out of every record. `key_file` behaviour is unchanged.

## Settings for the owner's step

```toml
[jev]
projects = ["docket", "sk", "dot"]
key_ref = "op://<vault>/<item>/<field>"   # instead of key_file; set one, not both
```

`key_file` keeps working unchanged. A missing, locked or slow 1Password, or an absent item, ranks medium and sends nothing. Go still succeeds.

## Evidence

- `cargo test -p docket-platform --features client --lib -- https op bounded`: 10 passed. Includes the fake-`op` read, stderr dropped, a slow `op` killed at the deadline, missing program, and refused references.
- `cargo test -p docket-core --test jev`: 13 passed. Includes the both-sources refusal and the non-`op://` refusal, and no `op` read without the opt-in.
- `cargo test -p docket-cli --test jev`: 10 passed. These run the real binary with a fake `op` first on PATH and a recording `curl`:
  - A 1Password reference supplies the key with no key file. `op` is called with `read --no-newline op://...`. One request. The key is not in stderr, the record, or `docket score` output.
  - A failing read (exit 1, the key on stderr) sends nothing. Go succeeds and ranks medium. Neither stdout nor stderr contains the key.
  - A hanging `op` (sleep 30) does not hold Go past 10 s. Nothing sent.
  - `key_ref` with `key_file` is refused before `op` runs. Go still succeeds.
  - No `op` call without the opt-in for that repo.
- Clippy clean on `docket-platform` and `docket-core` (`--all-targets`, `--features docket-platform/client`).
- `cargo fmt --all --check` clean.
- Final gate, from `~/dev/utils/docket`, under the shared lock, at `258dd512`:

```
flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-vkc --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Output:

```
check_gate docket-vkc: ok
gates feat/docket-vkc-jev-1password: ok
```

Earlier failed gate logs are `builds/docket-vkc/gate-fail-1.log` (test-lint nits in my tests, fixed in `6bad7dc0`) and `gate-fail-2.log` (`capacity.rs` unnecessary qualifications in the pre-merge tree, resolved by the merge to `41e73bb4`).

## Review notes

### Standards
- Fixed: `fs::write` in a test (disallowed), `Result::ok` drops in `op_key` (disallowed), `from_utf8_lossy` in CLI tests (disallowed; replaced with a byte-level leak check), and `assert!(...is_empty())` (replaced with `len()` assertions).
- Fixed: `op_key` restructured around a `read_op_key` helper.
- Open: none.

### Spec
- `key_ref` in `[jev]`, both-sources refusal, `op read --no-newline`, no account flags, 5 s deadline counting op's time (request budget shrinks), medium and Go-never-fails on every failure path. All covered by tests above.
- Fake `op` on PATH in tests. No live 1Password or TypeSafe call from tests or the gate.
- Help, skill text and catalog: docket does not currently document `[jev]` anywhere (I checked `skill.txt`, `help.rs` and `catalog.rs`; `[jev]` appears only in design docs and the nwi.20 report). So there was no settings example to update. I did not add documentation.
- Owner step wording (the ticket's Touches item) lives in the owner step `docket-s-782b7c34217e4512`, not in the repo. This report gives the exact settings for the coordinator to file.

### Risk
- Secrets: the key travels only on `op`'s stdout and curl's stdin config. It is not in argv, errors, records, logs or `Debug`.
- Child process: `op` is found on PATH, the same trust model as `curl` and `git`.
- Concurrency: the process-wide cache is protected by a `Mutex`. A window process calls `op` at most once per reference, while the Go lock is held by the scoring pass.
- Wire formats and public APIs: `Settings` gains `key_ref`. The `docket-platform` public surface gains `op::read_secret`. No stored record format changes.

## Remaining / open
- **Window and cache:** a process-wide cache that remembers failures means a window started while 1Password is locked will not score until restarted, even after unlock. This follows "read at most once per process" literally. If you want retries in the window, the cache should keep failures only for the current action. Decision needed from the coordinator.
- **Live check:** 1Password is not exercised live. Owner step: set `key_ref`, unlock the app, approve a ticket in an opted-in project, and run `docket score <id>`.
- **Discovered:** the `[jev]` settings example in the owner step should show `key_ref` as an alternative to `key_file`. The step wording is outside this repo.
- **Test gap:** "op missing" is tested at the platform level (nonexistent program path). At the CLI level, `/usr/bin/op` exists on this machine, so a PATH-level missing test would need a sandbox without it. Covered by a different error path and not by a CLI test.

## Commits
- `cc945aaa` feat: read secrets through the op CLI inside a deadline
- `223eb818` feat: Jev key from a 1Password reference in [jev] key_ref
- `6bad7dc0` test: byte-level key leak check for op tests
- `258dd512` Merge integration tip into feat/docket-vkc-jev-1password (`41e73bb4`)

## Try it
Not user-facing (Visual change: No). No preview, walkthrough or recording. The owner's live check is listed under Remaining.

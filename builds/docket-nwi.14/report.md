# Report: docket-nwi.14 (refuse slot-wait holds)

Branch `feat/docket-nwi.14-refuse-slot-holds`, commit `cbb9f869`, based on `5cf1ebd3`.

## What changed

- `crates/docket-core/src/pickup/slot_wait.rs` (new): `is_slot_wait(reason)` word list and the refusal text `REFUSAL`. Matches on whole words, lower-cased and split on non-alphanumerics:
  - phrase prefixes: `build slot`, `slot wait`, `build limit`, `waiting for a slot`, `slots in use`;
  - `N of M in use` (for example `8 of 8 in use`);
  - the word `capacity`, unless it directly follows `docket` (so the command name alone passes).
- `crates/docket-core/src/repository/store/holds.rs`: `hold_with_recheck` (the single creation path for `hold()` and the CLI) returns `invalid(REFUSAL)` before any other check. Doc `# Errors` updated. Existing hold files are untouched and still load.
- `crates/docket-core/src/pickup.rs`: `pub(crate) mod slot_wait`.
- `crates/docket-core/tests/slot_holds.rs` (new): store tests.

Nothing a user sees changes beyond the new refusal message. The public API is unchanged (`pub(crate)`). No persistence or wire format changes.

## Evidence

- Unit (`slot_wait`): refusals for 14 reasons (including `BUILD SLOT`, `8 of 8 in use`, `at capacity`, `waiting for capacity`). Near-misses still pass: `Waiting on the slot allocation decision`, `Slot machine design`, `Build of docket-abc is green`, `Waiting for review of docket-abc; see docket capacity`, `Waiting on the 2 of 3 checks in CI`, and others. Red first (refusals failed), then green.
- Store (`slot_holds.rs`, 3 tests): slot-wait reasons refused for every wait kind (`ticket`, `rescope`, `instruction:`, `condition:harness` with a valid recheck, `owner`, pull-request URL), and no hold file is left behind. Real dependency holds with unrelated reasons still work, including a ticket titled "Capacity planning". A hold file written with a slot-wait reason before this change still loads.
- CLI probe (scratch repo under /tmp, sandboxed HOME, removed afterwards):
  ```
  docket hold app-d4e --waits-on rescope --reason "waiting for a build slot (8 of 8 in use)"
  error: /tmp/slotprobe.5fvj: This hold is a slot wait. Docket shows slot waits itself: leave the ticket as waiting for a slot.
  (exit 2)
  docket hold app-d4e --waits-on rescope --reason "Revisit scope with owner"   -> exit 0, listed by hold --list
  ```
  The usage line that follows the error is the CLI's existing handling of invalid input, not something added here.
- `cargo test -p docket-core --locked`: all suites pass. `cargo clippy -p docket-core --all-targets`: clean. `cargo fmt`: applied to `docket-core`.

## Code review

Diff against `5cf1ebd3`, four files, +253 lines.

- Standards: pass. Workspace lints respected (no `unwrap`, `expect` in non-test code, indexing or `as` casts; `fs::write` replaced by the house `File::create` + `write_all` after clippy flagged it). Doc comment updated. Fixed in the commit.
- Spec (ticket acceptance and decisions 11 and 26): both acceptance checks met. Same refusal for every wait kind. No change to how slot waits are shown (nwi.11/nwi.13 untouched).
- Risk:
  - Persistence, wire formats, public API: none changed.
  - Concurrency: the check is pure and runs before the store lock, so no new locking.
  - Shared config: none.
  - Open judgement (see below): the word list is a heuristic.

Findings: none Critical or Important open.

## Open and unverified

- Word-list judgement for the owner: a bare `capacity` refuses any reason containing that word, for example `waiting on the capacity planning ticket docket-x`. The brief's list includes `capacity`, so I kept it. If that is too broad, narrow it to state phrases such as `at capacity`, `no capacity`, `over capacity`. Needs owner sign-off.
- `ask` (question or step id) and `owner` hold kinds: the refusal runs before any kind-specific logic, so they are covered structurally, but only `owner` and the pull-request URL are exercised in tests. Not tested for `ask`.
- Not done (out of scope): changes to how slot waits are shown (nwi.11, nwi.13).

## Discovered work

None created here. Coordinator to decide whether the `capacity` word rule should be narrowed (see above).

## Try it

Not a registered app and no browser surface, so no devserve preview or walkthrough. CLI only:

- Build: `cargo build -p docket-cli` in `~/dev/utils/slotholds`, then run `target/debug/docket hold <id> --waits-on <target> --reason "waiting for a build slot (8 of 8 in use)"`. Expect exit 2 and the refusal text. Use a real ticket that is approved and `go`-marked, with `HC_TERMINAL_ID` set.
- Expect an unrelated reason such as `Revisit scope with owner` to succeed.

## Processes

No child agents, no Herdr terminals started by this build. Nothing to `hc kill`. No push, PR or merge.

## Commits

- `cbb9f869` feat(docket-nwi.14): refuse slot-wait holds

## Final gate

Run under the shared lock, from the main checkout, with the brief's command:

```
flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.14 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Output: `check_gate docket-nwi.14: ok`, `gates feat/docket-nwi.14-refuse-slot-holds: ok`, exit 0. `gates.json` records base `5cf1ebd3`, tip `cbb9f869`, exit 0. The gate covers fmt, clippy, tests, cargo-deny, lint floor, text guard and the Python tests (`scripts/gate.sh`).

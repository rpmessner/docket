# Round 3: docket-nwi.14

Merged `origin/feat/docket-dnc.37.3-split-desk` at `793ad20291e89ba9098e58b966c2a83f140f1ef5` into `feat/docket-nwi.14-refuse-slot-holds`. Merge commit: `a180cd90173741749651ae32cec1f1fbb77f78b9`. Worktree clean; no push or PR operation.

## Conflict resolution

- The only conflict was add/add in `tickets/docket-nwi.14.md`. The copies differed only in `stage`; I kept the integration branch's file byte-for-byte (`merge-approval` rather than the branch's stale `correct`). No ticket status, prose or acceptance check changed. I did not edit the ticket in the main checkout.
- Git auto-merged `crates/docket-core/src/pickup.rs`, preserving the integration code and the `slot_wait` registration. No hand edits to product code or tests. Relative to the integration parent, the only delta is the existing classifier, creation guard, module declaration and store tests. Relative to the original feature parent, the classifier and its tests are byte-for-byte unchanged. The CLI, window and slot allocator match the integration parent: grants, lapse, pause and `docket capacity`'s `next`/`granted`/`waiting` were not changed by this resolution.

## Evidence

- `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-core --locked --lib slot_wait`: 2 passed, 0 failed.
- `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-core --locked --test slot_holds`: 4 passed, 0 failed. Covers every wait target including ask and condition, no file on refusal, unrelated reasons, and loading a pre-existing slot-wait hold. No new behavior to test red-first in this merge; round 1 records the original red/green check.
- Ran the freshly rebuilt `target/debug/docket` in an isolated temporary Git repo against an approved ticket and a dependency titled `Capacity planning`. The baseline reason exited 2 with the exact refusal, `hold --list` stayed empty, and the same dependency accepted `Await dependency review` with exit 0 and the expected recorded reason and target.
- `docket check` in the main checkout reported `valid: true`, no errors, and unrelated ticket warnings. The merge commit hook also passed. `git diff HEAD^2 HEAD --check` passed.

## Review notes

Reviewed `git diff 5cf1ebd33cd9c206b39aa89dd656e4e6031d1427...HEAD`, separating the already-merged integration changes with `git diff HEAD^2 HEAD`.

- **Standards — Ready.** No new suppression or state transition. The hold rule is still a pure classifier with one creation caller, not a second slot state machine. No Critical or Important finding.
- **Spec — Ready.** Decision 11, decision 26 and the Holds acceptance are met: the baseline reason is refused; unrelated reasons on real dependencies still work; already-stored holds are unaffected. No merge-induced change to slot presentation or allocation. The round-2 minor edge remains: `at capacity planning review` matches the prefix `at capacity` in `crates/docket-core/src/pickup/slot_wait.rs`. I did not broaden the round into a word-list change.
- **Risk — Ready.** The load-bearing fact is that the refusal runs before the store lock/write, not during read or replay. Level 4 proof: the store tests reject without writing and load a pre-existing record. Level 5 for the CLI result: the scratch probe confirms the refusal, no hold, then a successful real dependency hold. No new persistence schema, wire format, config, API signature or concurrency change relative to integration. Broader integration features were not independently re-reviewed; the workspace gate covered their tests.

## Final gate

First invocation did not start the gate: `main checkout lock busy after 5s; retry`. Retried under the same lock, with no bypass. This command ran from `~/dev/utils/docket` and exited 0:

```sh
flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.14 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-nwi.14: ok
gates feat/docket-nwi.14-refuse-slot-holds: ok
```

`builds/docket-nwi.14/gates.json` records the ordered gate list (`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, exit 0) for `a180cd90173741749651ae32cec1f1fbb77f78b9` against `793ad20291e89ba9098e58b966c2a83f140f1ef5`. The post-commit check using the explicit `~/dev/utils/skills/skills/dispatch/scripts/closeout.py` path also exited 0 with the same output, reusing that exact-head receipt. The gate covers fmt, warning-denied workspace Clippy, workspace tests, cargo-deny, lint floor, text guard and the Python suites.

## Try it

CLI only. In an isolated test repo with an approved ticket and an open dependency, run `docket hold <ticket> --waits-on <dependency> --reason 'waiting for a build slot (8 of 8 in use)'`. Expect exit 2 and the refusal pointing to waiting for a slot. Repeat with `--reason 'Await dependency review'`; expect exit 0. No browser check, preview or walkthrough applies to this round.

## Close-out

No merge-resolution work remains. The plain command terminals `t38f` (focused tests), `t38g` (lock contention), and `t38j` (passing gate) have all exited. No interactive child agents or preview processes were started.

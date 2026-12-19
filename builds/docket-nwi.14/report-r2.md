# Report r2: docket-nwi.14 (refuse slot-wait holds)

Branch `feat/docket-nwi.14-refuse-slot-holds`. Commits on top of base `5cf1ebd3`:

- `cbb9f869` feat(docket-nwi.14): refuse slot-wait holds (round 1)
- `3773665d` fix(docket-nwi.14): narrow capacity to slot-wait states (round 2)

## Changes this round

1. **Narrowed `capacity`.** A bare `capacity` word no longer refuses. Only these phrases do, matched at the start of a word: `at capacity`, `no capacity`, `over capacity`, `capacity reached`, `waiting for capacity`, `full capacity`. Module: `crates/docket-core/src/pickup/slot_wait.rs`.
   - Near-misses that now pass (unit test `bare_capacity_and_real_dependencies_still_hold`): `waiting on the capacity planning ticket docket-x`, `Capacity planning review`, plus the earlier `Waiting for review of docket-abc; see docket capacity`.
   - Refusals still hold (`slot_wait_reasons_are_refused`), including `no capacity for this project`.
2. **`ask` wait kind.** Store test `slot_wait_reasons_are_refused_for_an_ask_target_and_leave_no_hold` in `crates/docket-core/tests/slot_holds.rs`. It creates a real owner step (`Steps::open(root).create(...)`), then:
   - a slot-wait reason on that step ID is refused with the required message and leaves no hold file;
   - the same step accepts an unrelated reason (passing the repo root as `roots`, which an ask target needs), so the refusal is the reason's, not the target's.
3. **Integration tip.** You said `feat/docket-dnc.37.3-split-desk`. I fetched it explicitly (`git fetch origin feat/docket-dnc.37.3-split-desk`). FETCH_HEAD is `5cf1ebd3`, already my branch's base, so `git merge FETCH_HEAD` reported "Already up to date". No merge commit was needed. `main` was not merged.

## Evidence

- `cargo test -p docket-core --locked --lib slot_wait`: 2 passed.
- `cargo test -p docket-core --locked --test slot_holds`: 4 passed (ask-target test, every-wait-kind test, unrelated-reasons test, existing-holds-still-load test).
- `cargo fmt -p docket-core`: applied, no residual diff.
- Full gate and clippy: below.

## Code review

Diff against `5cf1ebd3`: `pickup.rs` (1 line), `pickup/slot_wait.rs`, `repository/store/holds.rs` (guard, 5 lines), `tests/slot_holds.rs`.

- Standards: pass. Lints respected; the module doc now says capacity counts only as a state. No leftover loops or indexing.
- Spec: acceptance from the ticket met (refusal message, real dependency holds still work). Decision 26 is narrowed to the six capacity states at the owner's request.
- Risk: no persistence, wire format, public API or config change. Check is pure, before the store lock.
- Findings: none Critical or Important open.

## Open

- Prefix matching means `at capacity` also refuses a reason like `at capacity planning review`. Narrowing further would need whole-phrase matching. I did not change it; flagging for the owner.
- The usage line after a refusal in the CLI is existing invalid-input handling, unchanged.

## Try it

CLI only, no app or browser. Expected behaviour as in round 1: a slot-wait reason exits 2 with the required message; `Revisit scope with owner` succeeds. Not re-probed this round, since the change is confined to the word list and is covered by the unit and store tests.

## Final gate

Command (locked, from the main checkout, as the brief specifies):

```
flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.14 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Result lines:

```
check_gate docket-nwi.14: ok
gates feat/docket-nwi.14-refuse-slot-holds: ok
```

Exit 0. Passing HEAD `3773665d25a3cba291bc3d9b35436d9d679c886e`. `gates.json` records tip `3773665d...`, exit 0.

Recorded gate list for the touched paths (second closeout path, run from the docket checkout as the brief specifies, same command list, one gate):

```
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh   -> exit 0
```

Result: `check_gate docket-nwi.14: ok`, `gates feat/docket-nwi.14-refuse-slot-holds: ok`.

## Processes

No child agents, no Herdr terminals started. Nothing to `hc kill`. No push, PR or merge.

# docket-nwi.46: Owner stops free build slots

## What changed

An owner stop frees a slot once the build terminal reports `idle` or `done`, or is gone. A working terminal or one with an unknown status still counts; an unresolved redeemed launch still reserves its slot. Ordinary dependency holds keep their existing behavior. Freeing a slot does not release unpublished path claims.

A read records the pause in slot history. After release, the next ranked read puts the build back in the finishing queue as `resume`, with its original Go time and normal ranking inputs. Resumes compete for grants under the same limit as all other builds. A resume grant is listed in `granted`, not in `next` for new starts.

**Contract for docket-nwi.47:** `docket capacity --json` adds optional `paused: string[]`, a sorted, machine-wide list of ticket IDs whose stop holds no slot. The key is omitted when the list is empty or capacity could not rank. `slots_paused` keeps its existing, separate meaning. The hold already links to the stop through `waits_on: instruction:<id>`; no hold field was added. The slot journal adds `event: "owner_paused"`. No window presentation changed; displaying the list belongs in the consumer follow-up.

## Evidence

- Red on the base: stopping an idle launch left `free: 0`, `next: []`, and the next ticket at place 1. Before resume logic, releasing two stops returned `waiting: []` instead of two `resume` entries. A further red case showed a listed pause on a pre-history build did not requeue on release. All three passed after their fixes.
- The CLI suite passed 74 tests and the lifecycle suite passed 3. Coverage includes release of a counted self slot (`running` and `repo_running` both go from occupied to free), a working or unknown terminal retaining its slot, an ordinary dependency hold, and two resumes sharing one slot in order. A collision-enforced fixture grants disjoint work while the paused build's unpublished edits continue blocking the overlapping ticket.
- After the lint-only corrections, all-targets/all-features Clippy with warnings denied and the six focused owner-stop CLI tests passed. `docket check` reported no validation errors.

## Review notes

- **Standards:** `Paused` and its refusals live in the existing lifecycle table; the matrix and Mermaid tests agree. Fixed Clippy findings by extracting stop-event selection, moving queue filters to the queue reader, and boxing the CLI's large ranked result. No lint exceptions or protected-file changes.
- **Spec:** Fixed a gap found in review: a quiet owner-held build with no existing slot history is now journaled and can requeue. A hold created and lifted without any intervening ranked observation has no pause line; the existing explicit `docket slot ask <ticket> resume` path remains available when Docket has build evidence. Tested the CLI against a scratch repo and fixture Herdr, not by stopping a real build.
- **Risk:** The reader journals the pause and grants under the machine lock. It does not subtract observed working terminals or discard an unresolved launch. The CLI collision fixture covers paused work; the exhaustive collision model still covers its existing no-hold bounds. Older readers skip the new history event, so automatic requeue requires an updated reader.

## Commits and final gate

- `254c2200` Free slots for owner-stopped builds
- `2995172a` Requeue paused builds that predate slot history
- `97a1e848` Keep the slot reader within the lint limits

Cached `origin/main` (`f8e364126ac4675e58befc9342632ba623d49a88`) was already an ancestor. Final clean HEAD: `97a1e848e962f484a55647a2a0fc9cf5331e9f66`.

From the main checkout:

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.46 --gate-timeout 7200 --gate 'env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

`builds/docket-nwi.46/gates.json` records both commands in that order, each exit 0 on final HEAD. The earlier workspace gate stopped on lint findings; the rerun in Herdr `t6sd` exited 0:

```text
check_gate docket-nwi.46: ok
gates fix/docket-nwi.46-stop-frees-slots: ok
```

No interactive test sessions, previews, or windows were started. The gate and test command terminals exited.

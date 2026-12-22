# docket-p9m.19.10 build report

## What changed

With collision enforcement on, a ticket with no `Paths:` can receive and redeem a grant when no other file-editing work claims the target. Its footprint stays unknown, so it blocks other file-editing tickets on that target. The existing no-file exception and missing-roster refusal still apply. If no slot is free, an unblocked unknown ticket joins the normal queue instead of reporting a collision wait.

`crates/docket-core/src/slots/` uses one verdict predicate for admission, revalidation, and collision waits. The collision model now ranks the unknown ticket first and requires it to receive a grant. It also requires a later grant after landing and after discard. Neither exclusion nor redemption property changed. `.agents/skills/verify-collisions/SKILL.md` no longer lists gap 1.

Commits on `fix/docket-p9m.19.10-unknown`:

- `0a723efd5281075b1bde802404e37b1fe38fe032` grants lone unknown footprints and adds tests.
- `0b2709ea758eca736813759ea5e4e53caccf6589` fixes two Clippy warnings in those tests; this is the clean, gated HEAD.

## Evidence

- Red, before the fix: `DOCKET_COLLISION_EXHAUSTIVE=1 cargo test --offline --locked -p docket-core --lib an_unknown_footprint_serializes` failed with `never reached UnknownGranted`. The focused tests also showed no grant for the lone unknown, the wrong winner when the unknown ranked first, and a false collision wait when capacity was zero. The existing refusal behind disjoint dirty work already passed.
- Green: `DOCKET_COLLISION_EXHAUSTIVE=1 cargo test --offline --locked -p docket-core --lib slots::reading::collision_model::an_un` passed all five tests. The model reached 8,829 states and 40,379 steps, audited 1,262 merges, and reached `UnknownGranted`, `GrantAfterLanding`, and `GrantAfterDiscard`.
- The three seeded runs exited 101 as intended. Dropping the in-read claim yielded two grants in the disjoint test and halted the searches at the first read. Dropping the stopped claim allowed a grant beside uncommitted edits. Ignoring the grant ID let a stale launcher redeem a replacement grant. All seeds were restored before the final gate.
- `docket check` returned `valid: true` with no errors. It reported existing record and claim warnings unrelated to this ticket.

## Review notes

### Standards

Ready. The predicate lives on `CollisionVerdict`, the slot lifecycle table remains the only transition path, and the patch touches no protected files. The first workspace gate found `items_after_statements` and `assert_is_empty` in the tests. The second commit fixed both without adding lint suppressions. No open findings.

### Spec

Ready against `docket-p9m.19.10` and decisions 3, 4, and 6 in `docs/specs/collision.md`. The focused tests cover grant and redemption alone, waiting behind disjoint work, and exclusion in the same read. The model covers retention and release. Gap 2 stays outside this ticket; record-only grants, configuration, and interface copy are unchanged. No open findings.

### Risk

Ready. The safety check is the in-lock insertion of the incomplete footprint before rank considers the next candidate. The disjoint test exercised the real slot read and failed when that insertion was removed (proof level 4). The grant pin and journal schema are unchanged. Dispatch's redemption consumer checks the grant identity and target, not footprint completeness. No live Herdr launch or browser check was run; the brief required neither. The sibling gap 2 branch has not been integrated here.

## Final gates

Base `a515236565aa4e19d0a5eee2fd3be231c02a3e42`; passing HEAD `0b2709ea758eca736813759ea5e4e53caccf6589`. Ran `closeout.py gate` from the main checkout. The receipt at `builds/docket-p9m.19.10/gates.json` records exit 0 for both commands, in order:

1. `env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh`
2. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`

Final terminal `t6f8` exited 0 with `check_gate docket-p9m.19.10: ok` and `gates fix/docket-p9m.19.10-unknown: ok`. The first attempt's Clippy failure is in `builds/docket-p9m.19.10/gate-fail-1.log`.

No implementation work remains for this ticket. The coordinator owns integration, publication, and ticket status. No child agents, previews, or windows were started. Check terminals have exited: `t6d4`, `t6d8`, `t6db`, `t6dd`, `t6dh`, `t6dj`, `t6dk`, `t6dn`, `t6dr`, `t6ds`, `t6f7`, `t6f8`.

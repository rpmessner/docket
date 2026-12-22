# docket-p9m.19.12 build report

## Changed

A started claim stops blocking its target when the ticket is closed or its loop records a retire, and Git, the forge, and Herdr show no remaining build. `Retiring design tip` counts as retire evidence, as does a final stage move to `end` with `retire` evidence. The reason text does not matter. The original checkout or branch, a live terminal, an unresolved pull, or unavailable evidence keeps the claim. An archived design branch is not a live build branch.

New starts, builds after a design pick, and grant revalidation use the same rule. Active grants and launches, other targets' claims, and the unknown-footprint rule are unchanged. The two additional files approved by the coordinator, `crates/docket-cli/src/slots.rs` and `crates/docket-cli/src/slots/poll.rs`, pass the pre-Git wait-journal position to core. An older absence read cannot release a newer start.

No launcher JSON fields changed. The `launcher_fields` lines in `crates/docket-core/src/consumer_contract.json` remain `"capacity": ["granted", "ids", "next", "remaining", "running", "status"]`, `"capacity.granted[]": ["expires", "job", "ticket"]`, and `"slot ask": ["state"]`. The slot suite includes the Dispatch field contract test.

## Evidence

- `cargo test -p docket-cli --no-default-features --locked --test slots`: 66 passed on the implementation commit before the base merge. Before the fix, the retired-design tests left two free slots and no grant for either a new start or an `after_pick` candidate. The closed-ticket fixture stayed blocked even after the merged pull reached the target. The detached-worktree fixture granted too early under the old retire rule. The self-blocker guard passed before the fix; both the reader and the recorded verdict named the rival, not the candidate.
- The same CLI fixtures keep an open pull, an unlanded merge, a local branch, a still-live stopped terminal, and an open ticket without a retire marker from releasing the claim.
- `cargo test -p docket-core --locked --lib an_old_retire_cannot_release_a_newer_start`: before the journal-position check, the stale reader granted the overlapping ticket. After the check, the reader returned `ExactOverlap` and withheld the grant.
- The directed race test runs with the collision model. The exhaustive searches kept their exclusion and redemption properties and all required milestones. The three seeded checks caught simultaneous overlapping grants, premature release of a stopped build at step 7, and redemption with the wrong grant ID at step 8. All seeds were removed.
- `docket check` in the main checkout returned `valid: true` with no errors and existing ticket warnings.

## Review notes

- **Standards.** Focused Clippy found two disallowed `Result::ok()` calls in `collision/git.rs`. Replaced them with explicit failure branches. Focused Clippy, formatting, and the final workspace gate passed. No lifecycle table or protected check changed.
- **Spec.** Reviewed against `7db0b7b17d5e899adfb210d94a813d7c285d6ae9` and `docket-p9m.19.12`. The Git fixture verifies that a retire record alone cannot release a detached checkout. The slot fixtures verify matching behavior for new starts and `after_pick`. No open findings within the agreed scope.
- **Risk.** Fixed the stale-snapshot race in `released_claims`: the latest `Started` must belong to the journal prefix read before Git. The directed reader test proves that the old snapshot cannot drop a newer stopped claim. The fixture for a merge not yet in the target proves the claim stays until Git contains the merge. No wait-history or wire format changed. Live behavior on the Mac remains unverified here.

## Mac follow-up

After the updated binary lands, run `docket capacity --json` in the affected checkout. Compare the six waiting tickets with their prior verdicts. A closed ticket or a recorded retired design round should disappear from the blockers once its original branch, worktree, live terminal, and retained pull are gone. Check an already queued `after_pick` alongside a new start, and confirm that real overlapping work and unresolved pulls still block. A ticket with no `Paths:` declaration can still wait under the unchanged rule.

An older open or held round with neither `Retiring design tip` nor a final retire stage still holds its claim. If any such IDs remain, they need a Dispatch follow-up or evidence backfill. No Mac changes were made in this build.

## Final gate

Implementation commit: `dcfecbc0`. Passing HEAD: `1d1824b763b6b5c57403378a66908c9def05a162`, after merging cached `origin/main` at `3357f7ebe29c6ac73166ee125180968cb61484cd`. The worktree is clean.

The gate ran from `~/dev/utils/docket` through `timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.19.12 --gate-timeout 7200` with these `--gate` arguments, in order:

```sh
env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh
```

Both exit codes are `0` in `builds/docket-p9m.19.12/gates.json`. Terminal `t6k5` printed:

```text
check_gate docket-p9m.19.12: ok
gates fix/docket-p9m.19.12-claim-release: ok
```

Scratch command terminals `t6j2`, `t6j9`, `t6jg`, `t6jm`, `t6jn`, `t6jt`, `t6k0`, `t6k4`, and `t6k5` have exited. No agent test sessions or previews were launched.

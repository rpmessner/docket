# docket-nwi.46: Main merged, both gates passed

Passing HEAD: `78818efc6e3276e42f6cd59a94aad5bd0ceae162`. Merged cached `origin/main` (`d1d3a1c422bf105c9dd77117cd6b3c0012752c4c`) into `ecf568df` with title `chore(docket-nwi.46): merge main into fix/docket-nwi.46-stop-frees-slots`. The worktree is clean. Nothing was pushed.

## Conflict resolution

Only `crates/docket-core/src/slots/reading.rs` conflicted. The four overlaps were:

1. Kept `Open::access` and replaced the old `joins` predicate with main's `joining_kind`.
2. Kept main's `open_kind` and build evidence. Recompute `done` inside the transition loop so missing design alone does not finish a paused job.
3. Pass `first_join.is_some() || rejoin` to `Open::access`. Keep the owner-stop check when counting self builds.
4. In `read`, pass `None` for the explicit ask, then refresh waiting design jobs before ranking. The collision reader still refreshes after grant revalidation.

The CLI tests merged automatically. No ticket conflict. Main's new capacity model now supplies an empty owner-stop set because its holds are ordinary holds.

**Consumer contract:** `docket capacity --json` adds optional `paused: string[]`, sorted machine-wide ticket IDs whose owner stop holds no slot. The field is omitted when empty or unranked. `slots_paused` is unchanged. The journal adds `event: "owner_paused"`; holds reuse `waits_on: instruction:<id>`. No window presentation changed.

## Evidence

- `cargo test -p docket-cli --no-default-features --locked --test slots --test stalled`: 107 slot tests and 33 stalled tests passed. This includes owner stops, ordered resumes, dependency holds and all three after-pick cases. The original failing cases are in `report.md`.
- `cargo test -p docket-window --lib --locked -- --exact input_tests::pull_buttons::fitted::pull_card_ends_one_padding_below_its_content input_tests::wake::send_back::send_back_reaches_local_coordinator_when_an_unrelated_terminal_exits`: both prior failures passed.
- `timeout 900 bash .agents/skills/verify-slots/verify-slots.sh`: all 5 capacity searches and 3 lock tests passed, including the existing known-gap reproduction. `docket check` returned valid with no errors and existing claimed-without-terminal warnings.

## Review notes

- **Standards:** Fixed two merged function-length warnings. Extracted the first-job retry rule and collected owner stops in the existing project loop before the parked-project check. Formatting, workspace Clippy with warnings denied, and `git diff --check` against the merged parent passed. No lint exceptions.
- **Spec:** The waiting design round changes to `after_pick` without changing a live grant. The owner-stop fixtures still free the slot, keep working or unknown terminals counted, and requeue two resumes in order under a one-slot limit. No outstanding ticket findings.
- **Risk:** `an_owner_stop_releases_capacity_but_not_unpublished_paths` passed: disjoint work gets the slot while overlapping work stays blocked. The models do not exercise owner-stop holds; the CLI fixtures do. No live build was interrupted. Mixed-version replay was not tested. Unrelated main changes since the original base were outside this review.

## Final gate

Ran once in `t7mq` from `~/dev/utils/docket`:

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.46 --gate-timeout 7200 --gate 'env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-nwi.46: ok
gate: slot 2 of 3 after 1108s wait
gates fix/docket-nwi.46-stop-frees-slots: ok
```

`builds/docket-nwi.46/gates.json` records both commands in order with exit 0 on the passing HEAD above. Publication remains with the coordinator. Command terminals `t7mb`, `t7mc`, `t7mf`, and `t7mq` exited. No interactive test sessions, previews or scratch windows were started.

## Summary

Tickets: docket-p9m.19.18

A closed ticket no longer keeps blocking other builds when a bare leftover branch remains. That branch is one named `<kind>/<ticket>-<slug>` whose pull request closed unmerged. For closed tickets, only a worktree or an open pull request now counts as a live build. A ticket whose loop record ends in retire, but which is not closed, keeps the old rule: any local branch holds the claim. Open and held tickets are untouched.

The change is in `retirements()` in `crates/docket-core/src/slots/collision/git.rs`. It has no user-visible change.

## Evidence
- Reproduced red first. In the fixture the first build merged and its branch was deleted, then a closed ticket kept a leftover `fix/<ticket>-second-try` branch and still blocked a candidate on `shared.rs` with `exact_overlap`. This confirms the leftover-branch guess: the local branch alone kept the claim.
- Green after the fix:
  - `a_closed_ticket_with_a_leftover_unmerged_branch_stops_blocking` grants the candidate.
  - `a_closed_ticket_whose_leftover_branch_has_an_open_pull_still_blocks` still blocks.
  - The full `slots` test binary passes: 112 tests.
- `verify-collisions.sh` passes: 14 tests, with the same bounds as before. The model has no bare-branch state, so it is unchanged.
- The skill doc's description of the retirement rule is updated.
- clippy and `cargo fmt --check` are clean.
- Final gate, run in `t7vf`: `closeout.py gate docket-p9m.19.18 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` passed with exit code 0.
- Recorded gate at HEAD `b7ae43cf`: `cargo test -p docket-cli --test slots`, ok.

## Merge Danger

**Door:** two-way

**Blast Radius:** slots

Medium. This releases collision claims, so a mistake would let two builds edit the same files.
- It releases only for closed tickets with no worktree, no open pull request, no live terminal and no retained pull. A closed ticket that has only an unpublished local branch (no pull request) now also releases.
- Slot decisions change only for closed tickets; a retire-recorded ticket that is not closed is unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

# docket-p9m.19.1 — Record collision verdicts without changing grants

## Changed

- Capacity records `clear`, `exact_overlap`, `unknown_footprint`, or `unavailable_roster` in machine-local wait history on grants, starts, and verdict changes. Neither rank pass consumes the verdict. Grants, pickup, holds, tickets, merge approval, and CLI/window presentation are unchanged.
- Collision inputs are literal `Paths:` entries in `## Touches`, worktree commits against the cached target tip, staged/unstaged/untracked paths, and pinned open PR changes. Git reads do not fetch. The CLI and window prepare snapshots before taking the slot lock; the locked read rejects pins superseded by another capacity read. A stopped build keeps unpublished paths, a clean handoff leaves the PR claim, and a merged PR keeps its claim until the launch target contains the merge. Finishing evidence only excuses a known pre-round overlap with an inactive sibling.
- Product commits: `e30b5615` (observations), `95a983df` (decouple review pickup from pin decoding), `f4de82de` (forge boundary). Final head: `0dc24edbc703492ea87b78bb9c819c09d7990296`, merged with the announced `1b77418e4fa020dde62be9b24967378f99176d11` integration tip. Earlier announced tips `88e64ddc` and `c22fcdb2` were also merged. SSH fetch was unavailable in the worker; the coordinator-updated local tracking ref matched each announced SHA.

## Evidence

**RED** — With the focused `docket-cli --no-default-features --locked --test slots` target:

- `collision_evidence_does_not_change_actual_grants`: the fixture granted the same three tickets, but the grant history returned `Null` instead of `exact_overlap` (t4fh).
- `a_stopped_build_still_contributes_commits_and_dirty_paths`: `old.rs` from a rename scored `clear` instead of `exact_overlap` (t4fw).
- `a_new_pr_head_changes_the_observation_without_revoking_the_grant`: there was no change observation when the newer pin should have made the footprint unknown (t4g1).
- `malformed_collision_pins_do_not_change_review_pickup`: malformed collision metadata erased the existing review lookup and incorrectly granted two tickets instead of one (t4hs).

**GREEN** — `cargo test -p docket-cli --no-default-features --locked --test slots` passed 43 tests, including the malformed-pin regression (t4ht). The overlapping draft and the case-distinct path fixture grants exactly the same tickets in the same order with and without the draft. `cargo test -p docket-core --locked --test forge_boundary` and the focused CLI merge-visibility test passed (t4jx). The preceding combined focused run also passed 4 pure verdict, 24 history, and 17 rank tests (t4gy). `docket check` in the main checkout returned `valid: true`, no errors, and pre-existing work-branch/ticket warnings. `git diff --check` passed against the brief base and the final integration tip.

## Review findings

- **Standards:** Fixed the full gate’s `host_protocol_stays_in_forge` failure by moving the settlement request descriptor to `crates/docket-core/src/forge.rs`. The slot machine did not gain a transition: the scorer computes evidence before rank and the history adapter appends it. No open Critical or Important findings. Enforcement and launcher changes are out of scope.
- **Spec:** The fixtures cover the unlinked draft, case, repo/target isolation, rename endpoints, deleted and record paths, dirty worktrees, own-PR exclusion, changed and absent pins, clean handoff, close and merge visibility, and the finishing baseline. Confirmed abandonment reads Dispatch’s existing retirement record; the full Dispatch retirement procedure was not exercised here. No open Critical or Important findings. Pilot measurement is a separate ticket.
- **Risk:** Fixed malformed pin fields changing review pickup by decoding CLI review rows independently and treating malformed window collision-only metadata as unavailable for collision scoring. The actual-grant comparison and the malformed-pin fixture prove the main safety claim through the CLI (proof level 4); legacy wait history replay and the workspace suite passed. Unavailable Git objects produce unknown footprints; a missing confirmation from the bounded closure lookup retains the last pin. Live GitHub and an installed owner window were not exercised; no visual change or preview was requested.

## Final gate

From `~/dev/utils/docket`, using the coordinator’s extended timeout:

```sh
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.19.1 --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Recorded command list (in order): `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. `gates.json` records exit 0 on `0dc24edbc703492ea87b78bb9c819c09d7990296` against `1b77418e4fa020dde62be9b24967378f99176d11`. Final Herdr terminal `t4kv` exited 0:

```text
check_gate docket-p9m.19.1: ok
gates feat/docket-p9m.19.1-collision-verdict: ok
```

Queued gates `t4gz` and `t4hv` were canceled when their tips were superseded. `t4jg` failed at the forge boundary (gate-fail-1.log); its fix passed on `t4jy` before the final tip move and passed again on `t4kv`. All focused command terminals exited. No interactive test sessions or scratch windows were started.

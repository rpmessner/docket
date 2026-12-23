# docket-p9m.19.13: Show why a build is held by collision checks

Commit `16dff9bd5c9264bca3664e2cafd837e062e1b112` on `fix/docket-p9m.19.13-held-visible`. Reviewed against `789724f366defaddba99ff5bf38ef57c21681bc4`. The worktree is clean.

`capacity --json` now shows collision-held jobs in `waiting` without assigning them a place or taking a slot. `ready --go --json` exposes the same reason and gives a readable `why`. The text form of `ready --go` prints the reason under the ticket. No grant rules, window code, or protected files changed.

The coordinator revised the brief: keep `pickup: "waiting_for_slot"` and add `held_by` rather than introduce a pickup value. This keeps consumer contract v1 and avoids protected installer fixture edits. Publish Docket first. Then `docket-nwi.47` and the skills coordinator can teach Dispatch to read `held_by` when present and decide whether it belongs in `launcher_fields`. No guard declaration or consumer update is required for this release.

## JSON contract for docket-nwi.47

- A collision-held `capacity --json` `waiting[]` row has `ticket`, `project`, and `job` strings plus `held_by`. Held rows follow the ranked rows and omit `place` and `ahead`. Ordinary rows keep their integer `place` and array `ahead` and omit `held_by`.
- A collision-held `ready --go --json` row has `pickup: "waiting_for_slot"`, the same `held_by` object, and a human-readable `why` string. Use `held_by.kind` rather than parsing `why`. The row is absent from `ready --go --unclaimed`.
- `held_by` has one of these shapes:
  - `{"kind":"exact_overlap","blockers":[Blocker],"unknown":[Blocker]}`. Both arrays are present; `unknown` can be empty.
  - `{"kind":"unknown_footprint","candidate":true|false,"blockers":[Blocker]}`. `candidate` says whether the waiting job's own paths are unknown.
  - `{"kind":"unavailable_roster","missing":["target"|"target_tip"|"pull_roster"|"build_roster"]}`. No `blockers` field. A missing `pull_roster` reads as “Could not read the forge PR roster.”
- A `Blocker` has `source` (ticket ID or canonical PR URL) and, when known, `head` (Git SHA) and `paths` (an array of repo-relative path strings). Unknown values are omitted. The existing top-level `collision_waits` map is unchanged. `excluded.held_by_collision` is an optional count in the ready Go queue, separate from `excluded.waiting_for_slot` and `excluded.unclaimed`.

## Evidence

The exact-overlap CLI test went red on the base with `free: 2`, `next: []`, and `waiting: []` despite an unpublished overlapping build. Suppressing the unknown-footprint and unavailable-roster projections reproduced `waiting: []` for those cases too. With the final projection, all three tests check the verdict and pickup. The normal slot-wait test checks that `place`, `ahead`, and the pickup stay unchanged. The tests also cover refreshing a legacy journal and clearing `held_by` when the same verdict becomes advisory.

`cargo test -p docket-cli --no-default-features --locked --test slots --test contract` passed 75 slot tests and 3 contract tests. Focused core and CLI Clippy passed with warnings denied. The collision model's seeded checks caught overlapping grants on read one, a dropped unpublished claim on read seven, and stale redemption on step eight. All seeds were restored before the gates. `docket check` returned `valid: true` with no errors and existing ticket warnings.

## Review notes

- Standards. No open findings. Fixed lint findings without exceptions or protected changes. The slot lifecycle table and effects are unchanged.
- Spec. No open findings against the revised brief. The tests distinguish every verdict and preserve an ordinary slot wait. No window behavior was added.
- Risk. Fixed a replay hazard found in review: an unchanged verdict can need a new pickup marker, but that marker must not repeat a handoff observation. The journal stores the marker independently of admission evidence. The legacy-journal CLI test proves the marker can be added without replaying the observation. The exhaustive model and seeded checks cover exclusion and redemption. `ready --go` reads the last ranked journal without ranking again. After upgrading, run `capacity` once to expose holds on old journal entries. Dispatch consumption is not verified here and belongs to `docket-nwi.47`.

## Final gates

`closeout.py gate` returned `check_gate docket-p9m.19.13: ok` and `gates fix/docket-p9m.19.13-held-visible: ok`. The receipt in `builds/docket-p9m.19.13/gates.json` records exit `0` for both commands, in order, at HEAD `16dff9bd5c9264bca3664e2cafd837e062e1b112`:

```sh
env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh
```

Gate terminal: `t6y0`. Focused and seeded command terminals: `t6x1`, `t6x3`, `t6x4`, `t6x6`, `t6x8`, `t6xd`, `t6xg`, `t6xj`, `t6xn`, `t6xp`, `t6xs`, `t6xv`, `t6xx`. All exited. No child agents, preview, or scratch window.

## Try it

From this worktree, run `cargo test -p docket-cli --no-default-features --locked --test slots collision_wait_`. The tests create their own Git, Herdr, and forge fixtures. Expect four passing tests. After release, in a project with collision enforcement and a blocked Go ticket, run `docket capacity --json` first, then `docket ready --go --json`. Look for the same `held_by` object in both outputs. This CLI-only change has no preview URL, database, walkthrough, or recording.

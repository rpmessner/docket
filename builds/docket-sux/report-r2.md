# docket-sux: Project type and outstanding requirements on pull cards

## What changed

The card header names the project type. Personal cards show the outstanding gate and review checks; prototyping cards show the outstanding build and tests. A confirmed protected-path change shows **Needs Approve: changes protected paths** instead. Production gets the type label only. A chip describes missing evidence, not permission to merge. **Approve**, **Send back**, and the merge verdict are unchanged.

The listing reads the existing `Store::merge_evaluation` for the displayed URL and exact head. It checks the live refs again after reading the file pages, including both paths of renames. If the metadata cannot be confirmed, the card does not claim a protected-path refusal. Additional forge reads have a shared time limit per project listing and are not issued for production or watch-only projects.

## Evidence

Captured: 9d4e3cab0d9f209c40db39d392e68b9605448bc4 83dacdd94aa5e0d731957bda1a84ea63d9a0a772

Private headless Sway, native Docket binaries, made-up `alpha` and `beta` projects, local stage logs and a stub `gh`. The crop contains only the three cards. `builds/docket-sux/evidence/manifest.json` lists the four new image pairs.

Visual change: docket-sux/mixed-1198-dark: Production gets its label only. Prototyping shows build and tests beside the branch; the protected-path chip wraps.

Visual change: docket-sux/mixed-658-light: The same three full cards. The protected-path chip fits beside the branch; the existing repo chip wraps.

Visual change: docket-sux/personal-1198-dark: The three Personal cards show two, one, and zero outstanding chips. The second chip on the first card wraps.

Visual change: docket-sux/personal-658-light: The same two, one, and zero requirements in the light, narrow view.

### Differences from the approved pictures

None. `magick compare -metric AE` found **0 differing pixels in each of the eight crops** against the published Before and Branch row images at `237f459f820b316b7264b390c54b748baf1071af`. All projects uses the branch row on the full cards, as approved in `docket-q-73b199b377e3f57a`, rather than the title in the superseded mockup.

### Tests

- RED: `cargo test -p docket-window --locked --lib personal_card_shows_both_outstanding_requirements` failed before implementation because the Personal label was absent. GREEN: the full `input_tests::pull_buttons` slice passed 38 tests. The five new render tests passed again after the gate fixes.
- `cargo test -p docket-window --locked --lib pulls::forge::merge_info` passed all three cases: preserve both paths, refuse a mismatched head, and discard files if the base moves during pagination. `cargo test -p docket-core --locked --test forge_boundary` passed after the fixture was changed to use the existing URL helper.
- The built `docket pull show --json` against the Personal fixtures returned `missing`, `missing`, and `type_personal` at their displayed head. The native captures exercised the same fixture through the real listing and renderer.
- `docket check --json` in the ticket checkout: valid, zero errors, 21 unrelated warnings.

## Review notes

### Standards

Reviewed against the brief base and against `9d4e3cab`, which isolates the ticket diff. Fixed banned `Result::ok` and `Cell` usage, warning-producing assertions, and a literal host path in a test fixture. The feature adds no lint exceptions and touches no protected files. No open Critical or Important findings. Declined to judge code inherited from the integration merges.

### Spec

The render checks cover gate + review, review only, neither, prototyping, the protected-path refusal, and production. They also show that an earlier head's chips do not carry over and that an already-allowed route does not display another route's requirements. No open Critical or Important findings. macOS and real GitHub were not exercised; the images are Linux/Wayland and the forge responses are fixtures.

### Risk

The load-bearing check is that a path-based chip only uses complete file metadata reconfirmed at the displayed refs. The forge-reader tests exercise the actual reader seam, and the native window renders the protected-path fixture through the production listing. No approval writes, policy changes, or wire-format changes. A slow forge can leave its path check unreadable for that refresh; the card omits the protected-path chip rather than guessing. Large live GitHub queues were not measured.

## Try it

No browser preview, database, or walkthrough recording: this is a native window. Open **Pull requests** in a tracked Personal or Prototyping project. Compare a pull with an outstanding check to one whose checks have landed. The type stays next to the project; the missing chips disappear as evidence lands. Switch to **All projects** to see the same placement on full cards. Use the manifest for deterministic fixture views without changing any real pull request.

## Final gate and handoff

Exact recorded command list: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`.

Run from the ticket checkout with `timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-sux --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. `gates.json` records exit 0 at `83dacdd94aa5e0d731957bda1a84ea63d9a0a772`.

```text
check_gate docket-sux: ok
gates feat/docket-sux-pr-type: ok
```

Earlier gate logs record the fixed lint violations, the known pull-observation `WouldBlock` flake, and the fixed forge-boundary test failure. The last full gate passed unchanged at the recorded head.

Feature commits: `a5118ab2`, `0f282551`, `83dacdd9`. The coordinator's resolved integration pin `9d4e3cab` is merged. The later #496 tip (`070066c4`) arrived while the final gate was running and was left out as instructed. No other remaining build work at this pin.

No child agents or scratch windows remain. Finished command terminals for retirement: `t5jd`, `t5jj`, `t5jm`, `t5jn`, `t5jq`, `t5jv`, `t5kj`, `t5kx`, `t5kz`, `t5m2`, `t5m4`, `t5md`, `t5mh`, `t5mj`, `t5mp`, `t5ms`, `t5mt`, `t5mx`, `t5n2`, `t5nn`, `t5nq`, `t5nr`, `t5ns`.

# docket-075: stalled accounting for same-repo Backlog blockers and the window

## Summary

- A Go ticket blocked by a Backlog ticket in the same repo is now accounted as `blocked_by` ("waiting for <ask>") when an open owner question or step names that blocker or one of its ancestor epics, by ticket or by evidence. It was stalled before. This reuses vbd's matching rule (`ForeignAsk::names`, now a shared `names_any`) and the existing `blocked_by` kind. The contract is unchanged.
- The window's stalled list gives the same accounting as `docket stalled`. It passed `foreign_asks: &[]` before, so the cross-repo case from vbd now shows as `blocked_by` there too. Asks come from `Model` data the window already holds (`model.questions`, `model.complete_steps`), so there are no new reads and nothing new on the UI thread.
- `Evidence.foreign_asks` is now a `Cow<'a, [ForeignAsk]>`, so the window can pass owned data. `foreign_ask_roots` is exposed from core so the window can find the repos to read. Hold is untouched (out of scope).

Commits on `fix/docket-075-stalled-local`, base `b5ff0302`:

- vbd's, merged in first because this builds on it: `14285ff8` (`fix(docket-vbd)`), plus the merge commit.
- Mine:
  - `75654451` same-repo wait (core, cli)
  - `a87b0cfc` window accounting
  - `8762b297` blank-line style fix from review

## Evidence

- Gate passed at HEAD `8762b297`: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` ran through `closeout.py gate docket-075` in Herdr terminal t89v, exit 0 ("gates fix/docket-075-stalled-local: ok"). It waited 4523s for a gate slot first. Recorded with the same single command at the same HEAD.
- `cargo clippy --workspace --all-targets` is clean. `cargo fmt --all` applied.
- `cargo test -p docket-core --test stalled`: 10 passed, including two new same-repo tests. One covers asks that name the blocker, by ticket or evidence, or its ancestor epic, as question or step. The other covers closed asks and asks naming something unrelated, which stay stalled.
- `cargo test -p docket-window stalled_asks`: 2 passed. Red check: with the window's `foreign_asks` emptied, the cross-repo test failed and passed again after restoring the implementation. The same-repo window test passes either way, because the local asks already come from `evidence.questions` and `evidence.steps`.
- `cargo test -p docket-cli --test stalled_asks` (vbd's test): 1 passed.
- No browser check and no design change (Design: None).

## Merge Danger

- Low. `Evidence.foreign_asks` changes type, so any out-of-tree constructor of `Evidence` needs `.into()`. The two in-tree CLI callers are updated.
- Same-repo matching only applies when the blocker has no foreign edge, so cross-repo behaviour stays as vbd left it.
- A same-repo ask that names an ancestor epic marks every Backlog blocker under that epic as waiting. That is the rule vbd set for cross-repo, applied here.

## Review notes

- Standards: one Minor (missing blank line in `pickup.rs`), fixed in `8762b297`. Clippy raised a `single_match_else`, a disallowed `fs::write`, a `from_ref` suggestion and an `unused_self`; all fixed.
- Spec: both parts covered; nothing unrequested. Risk axis not run.
- Test-fixture note: the question store rejects an evidence-only question, so test asks attach to an unrelated ticket and carry the target in evidence.
- No discovered work to file.

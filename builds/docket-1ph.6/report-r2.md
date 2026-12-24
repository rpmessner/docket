# docket-1ph.6 report, round 2: merge with docket-1ph.5 (#590)

Passing HEAD: see the SHA at the end. Branch `feat/docket-1ph.6-phone-approve`, not pushed.

## What changed

Cached `origin/main` contains "Merge pull request #590". `git merge --no-ff` conflicted in `inbox.rs`, `inbox/screen.rs` and `inbox/terminal.rs`. I took 1ph.5's three files as the base and re-added pull Approve through its framework, so there is one FSM table and no duplicated states.

- **FSM:** 1ph.5's table is unchanged. Pull Approve reuses its `Detail + Prepare => Review`, `Review + Confirm => Saving`, `Saving + Saved/Failed => Queue` and `Review + Revoked`. My separate Review/Saving states and my table are gone.
- **`write.rs` (per item kind):**
  - `Intent::Approve`, with confirm key `A` (every other intent confirms with `s`), label "Approve this head" and saved label "Approved for this head".
  - `plan()`: on a pull request, `a` opens the review. On a question, `a` is still 1ph.5's confirm answer.
  - `Target::Pull` and `Job::new` accept a pull request only with `Intent::Approve`, and nothing else with it.
  - `execute_with(job, boundary, path)` calls `approve::save`; `execute` calls it with the real `Host`. `Done::Moved` is new.
  - Keys shown on a pull's detail: "a Review approval". The "Owner access required" lines now show only when the boundary is not proved, for every kind.
- **`inbox.rs`:**
  - `press` in Review sends only on the intent's confirm key. For Approve that is capital `A`; `s`, `a` and Enter do nothing.
  - `settle` while reviewing an approval says "Pull request changed. Nothing approved. Review the new head." only if the head differs, otherwise "Pull request details changed. Nothing approved. Review it again."
  - `finish` maps `Done::Moved` to the exact refusal text and an approval refusal to "Nothing approved. <reason>". A notice failure uses 1ph.5's "…; notice not delivered".
  - The run loop drops keys that arrive in the same read as the one that opened a review (applies to every kind).
- **`screen.rs`:** the pull fields moved into `pull_fields`, which the review screen also shows (URL, full head, references, "Approves only the head shown above. Nothing is merged."). The footer shows the intent's own confirm key.
- **`approve.rs`:** reduced to `save(root, details, &dyn Boundary, path)`. It uses 1ph.5's `Boundary`/`Host`, so my own owner trait is removed. The save rechecks the boundary again inside the writer.
- `docket-core` `Approval::live()`, `moved()` and `catalog.rs` help text: unchanged from round 1.

## Shared tests

I did not change any 1ph.5 test or `scenarios.rs`; all still pass. I rewrote my own `approve/tests.rs` onto `View::with_boundary`, `press` and `Job`. In `tests/inbox_pty.py` I rewrote only my own test: the unproved path now shows the owner-access lines already on screen, so I force a redraw instead of waiting for a new "Nothing approved" banner.

## Evidence

- `cargo test -p docket-cli inbox`: 32 unit tests (1ph.5 scenarios and my approve tests). The PTY test passes.
- Fake forge, head A to B, rerun on the merged code through `Job`/`execute_with`:
  - Approve A: `Store::check(A)` is `OwnerApproved`, B is `Stale`.
  - Advance to B before confirm: `Done::Moved`, banner exactly "Pull request changed. Nothing approved. Review the new head.", no receipt for A or B, and B on redraw.
  - Capital `A` is the only confirm: `s`, `a`, Enter and a repeated `A` during Saving send nothing.
  - Owner lost at `a` or at `A`: refused, no job.
  - A refresh during Review that changes only readiness: the "details changed" text, not "head moved".
- Round-1 evidence for the real binary still applies: `docket pull show` reported A and `owner_approved`, and the real merge-approval check accepted pin A and refused pin B. Nothing there changed.
- `verify-merge`: unit tests OK; `verify-merge.py` exit 0, 441 file sets, 137 command checks, 0 discrepancies, on the merged tree.
- Gate: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.6 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → `gates feat/docket-1ph.6-phone-approve: ok` at the HEAD below.

## Try it

Terminal only, no preview. Same fake-forge steps as round 1:
```
DOCKET_PHONE_APPROVE_KEEP=/tmp/phone-approve-note nice -n 19 cargo test -p docket-cli --bin docket approving_a_saves
```
then run `docket pull show URL --json` with the fixture's env from the note file. Expect head `aaaa…`, `approved: true`, `reason: "owner_approved"`.

## Review notes

- **Standards:** clippy (deny) and fmt clean; no host strings outside `tests.rs`; no wildcard enum arms.
- **Spec:** unchanged from round 1. Details, a separate capital-`A` confirmation, the live recheck passing only the displayed head, the exact refusal text, and no retry.
- **Risk:** the merge verdict, receipt format and carries are untouched. The question and step writers are untouched, and their `s` confirm and `a` key are unchanged for their kinds. The same-read key drop is a small behaviour change for 1ph.5's reviews too (a `s` sent in the same read as the Enter opening a review is ignored). That is the safer direction.
- **Unverified:** the proved-owner path on a real owner-only host and a phone walkthrough. Only stub-owner and fake-forge paths ran.

## Remaining

Nothing in scope.

Passing HEAD: `42e51bbafa1061504a7de1d64211fab915b87fef`.

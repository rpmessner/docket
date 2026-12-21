# docket-2ht.2 — local updater core

Branch `feat/docket-2ht.2-updater-core`, clean at `122772d303d76e432a07aee28dad51022eef4b61`. No push, PR, real install, window, store or child terminals.

## Changes

- `3c1f928d`: `crates/docket-core/src/updater.rs` declares the eight states, effects and refusals with `docket_fsm::machine!`. Internal `docket updater table --json` exports legal steps; `docket updater identity --json` reports the embedded `DOCKET_SOURCE_SHA`, per-build ID and window feature. Manual builds without those variables return null identities, not invented revisions.
- `d3c13de7`: `scripts/updater.py` runs the policy. A detached local clone and separate Cargo root/target isolate the locked install. The Mac route reuses `scripts/mac/install.py` and the target's icon. Linux uses the same locked CLI install for CLI and window. One relative `current` symlink replacement selects the verified directory, including the component adapter's files and receipt. A pending record supports rollback and checking the first launch after an on-disk update. Ready keeps the old set live until click or close.
- `122772d3`: serialize with manual Cargo installs, guard redirected paths and cover backoff, drift and unenrolled operation.

## Evidence

- Red first: unresolved `docket_core::updater`, then missing Python executor. Final `cargo test --locked -p docket-core -p docket-cli --no-default-features --test updater` is the focused command; the full gate also runs both test binaries. All 112 pairs match the matrix; only Ready + Click requests relaunch. Nine scratch scenarios exercise the actual CLI policy, Git and filesystem with a stand-in Cargo and window: duplicate checks, supersession, busy, revocation, blockers, tampering, failed build, failed running identity and failed rollback, interrupted selection, next-launch verification, lock exclusion, offline retry and drift repair.
- Also built a real optimized, offline, locked Linux release at `d3c13de76657bddc91d91335eed127e920b45e71` through the executor in a disposable HOME. The selected CLI returned `{"version":1,"revision":"d3c13de76657bddc91d91335eed127e920b45e71","build":"build-785c23626044424884879554fb4fd6ab","window":true}`. A second poll returned Current. Scratch HOME removed.
- Real Cargo lock probe after the review fix: `--root` into a separate candidate succeeded while default-root install printed `Blocking waiting for file lock on crate metadata` and timed out as intended.
- `docket check` in main: valid, no errors; existing claimed-ticket warnings. `git diff --check 208119542c109f26312bb54967a7b2cca3d544a8...HEAD` clean.

## Review notes

Compared with `208119542c109f26312bb54967a7b2cca3d544a8` in this session.

- Standards: replaced untyped CLI JSON with typed serialized structs. Transition data, matrix and diagram share the pure Rust step; IO stays outside core. No lint exceptions.
- Spec: fixed a superseding target during Ready preflight so a click cannot transfer to a replacement. Rechecks consent, target and bindings; delayed window verification survives a process restart. A running instance is represented by an adapter, not controlled here. No new UI.
- Risk: the Mac directory lock alone did not exclude Linux Cargo. Fixed and proved with the live Cargo executable in scratch. Separate rollback errors retain pending evidence. No open critical or important findings for the executor. Old generation directories are retained; cleanup must respect running pins. A restarted updater rechecks and may rebuild a Ready candidate; the selector and pending launch record are durable, not the in-memory Ready object.

## Remaining integration and work_mac

The core is not a scheduled updater. The caller supplies trusted local source, authenticated `latest()` (None on revocation), component staging and effective-path/capability checks, and managed-window observe/relaunch/running callbacks. Enrollment must provision the stable links, ensure the Linux menu targets the stable CLI rather than a resolved build, and share the install lock for removal. The indicator must guard writes and preserve state around `click()`; startup calls `launched()`. Polling, enrollment, real paired components, status and visual work remain separate per brief. The source SHA variable matches docket-2ht.1; reconcile adjacent CLI routing changes on integration.

On work_mac, with owner authorization and disposable HOME only, check a real paired locked install, plist SHA, strict signing, Finder/Launch Services following the stable app link across swap and rollback, both executable identities and the manual-install lock. Exercise the managed window callback with preserved drafts and a failed relaunch, and verify a closed update opens nothing and checks the next launch. Not run here. Do not enroll work_mac from this build.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 after review fixes. Log: `/tmp/docket2ht2-final.log`.

```text
test tests::local_rollout ... ok
test tests::every_pair_and_only_ready_click_can_request_relaunch ... ok
advisories ok, bans ok, licenses ok, sources ok
text guard ok (1105 tests, 0 expectations)
Ran 10 tests in 0.261s
OK
Ran 29 tests in 0.065s
OK
```

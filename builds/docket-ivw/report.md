# docket-ivw report: other lock files use the bounded wait

## Summary

Four of the five `try_lock` sites now use docket-g33's `capacity::lock_within` (2s bound, 5ms retry). They still refuse when a competing writer holds the lock past the bound. `blockers.rs` stays on `try_lock_shared`, on purpose (see per-site table). One helper, no second copy. Lock file locations and formats are unchanged.

Per site:

| Site | Decision | Why |
| --- | --- | --- |
| `onboarding.rs:137` `update` (requests file lock on the dir) | bounded wait | Read-modify-write; a competing writer should refuse, a fork copy should not. |
| `pull/sent_back.rs:128` `Attempt::publish` (per-head `.lock`) | bounded wait | Doc says "refuse concurrent delivery"; still refuses, after the bound. The lock is held across delivery, see Risk. |
| `pull/receipt/store.rs:473` `publish_locked` (approval dir lock) | bounded wait | Approve path; competing writer still gets "Cannot verify saved approval". |
| `pull/receipt/store.rs:572` `publish_paired_locked` (approval dir lock) | bounded wait | Same as above, for signed v2 receipts. |
| `repository/blockers.rs:45` `read` (shared lock on common dir) | **kept refuse-if-held** | The code comment says a foreign read "never waits for another writer under our lock". That is a deliberate design, not a fork-window accident. Changing it would make every catalog read stall up to 2s per locked repo. **Open: see Remaining work.** |

## Evidence

Commits on `fix/docket-ivw-try-locks` (base `f538a2dc`, not pushed):
- `2f291fe1` refactor: share the bounded lock wait across docket-core (rename `CONFIG_LOCK_*` to `LOCK_*`, pub(crate); two helper tests).
- `fd9741f9` fix: wait briefly for other docket lock files (four call sites).

Mechanism under load (scratch probe `/tmp/ivw/probe`, outside the repo; same spawn-load as g33's probe: one thread spawns `true` ~3000 times while another loops open + lock + drop on a lock file, no competing holder):

| Mode | Runs | Lock attempts | Failures (WouldBlock) |
| --- | --- | --- | --- |
| `try_lock` | 3 | 1.14M / 1.41M / 1.21M | 131,719 / 169,965 / 139,857 (about 12%) |
| `lock_within` (2s) | 3 | 175k / 140k / 125k | 0 / 0 / 0 |

Site loops under CPU load (8 × `nice -n 19` busy loops, killed afterward; `RUST_TEST_THREADS=3`; 20 runs per binary, run with the already-built test binaries):

| Binary | Failures |
| --- | --- |
| docket-core `receipt` (covers store publish) | 0/20 |
| docket-core `signed_approval` (covers paired publish) | 0/20 |
| docket-cli `onboarding` (covers onboarding `update`) | 0/20 |
| docket-cli `pull` (covers sent-back publish) | 0/20 |

Caveat: I did not record a "before" run of these site loops. The existing site tests do not reproduce the fork window (it is rare); the before/after rate comes from the probe, which measures the same primitive the sites call. The site loops show no regression under load.

Tests:
- `capacity::lock_within_tests::lock_within_refuses_a_lock_held_past_the_bound` (bound `Duration::ZERO`, no sleep): passes.
- `capacity::lock_within_tests::lock_within_takes_a_lock_released_during_the_wait` (holder dropped from the main thread, no sleep): passes.
- `cargo test -p docket-core --test receipt --test signed_approval --test checkins`: 9 + 11 + 8 pass.
- `cargo test -p docket-cli --test onboarding --test pull --test receipt --test remote`: 2 + 3 + 17 + 30 pass.

TDD note: the helper tests cover the contract of the already-merged helper, so they pass before the site changes too. The site changes are a behavior change covered by the existing site suites and the load loops above, not by a red test. No new site-level fork-window test: the window is not deterministic without sleeps.

Final gate (`closeout.py gate docket-ivw`, under `gate.lock`, from `~/dev/utils/docket`): exit 0, `check_gate docket-ivw: ok`, `gates fix/docket-ivw-try-locks: ok`. Recorded in `builds/docket-ivw/gates.json`: base `f538a2dc…`, tip `fd9741f97e1316c79bdf90c17c589670edb56772`, command `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. `cargo fmt --check` clean at the same HEAD (checked before the final gate).

## Review notes

Code review of `f538a2dc..fd9741f9`, in this session, no subagents.

- Standards: no open findings. One helper, `LOCK_WAIT` shared, no `#[allow]`, workspace lints untouched, fmt clean; clippy ran inside the gate. Test module has no sleeps.
- Spec: four of five sites moved; `blockers.rs` kept as refuse-if-held per its comment; lock file paths and formats unchanged; refusal error (`WouldBlock` io error) unchanged in kind.
- Risk, concurrency: a held lock now costs up to 2s of retries before refusing (was immediate). Two cases a user can see: (a) `sent_back::Attempt::publish` holds the head lock across delivery, so a second publish during a delivery now waits up to 2s before refusing; (b) `onboarding::update` and the receipt publishes can wait up to 2s if another writer holds them. Same trade g33 accepted for `edit_config`. No deadlock: no site takes a second lock while waiting.
- Risk, persistence, wire formats, public API: none changed. `LOCK_WAIT` is `pub(crate)`.
- Critical/Important findings: none. Nothing to fix before the gate.

## Remaining work

- **Decision for Ryan (open):** `repository/blockers.rs:45` still uses `try_lock_shared`. A fork-window copy of a shared lock on a foreign repo's common dir can still make that read fail spuriously. Fixing it means letting catalog reads wait up to 2s under a writer. The code comment forbids that, so I left it. Options: (1) keep as is, (2) a shorter bound for shared reads, (3) lift the comment's restriction. I did not change it.
- Not verified: macOS (flock semantics differ); a site-level before/after loop at the same load (only the probe has a before number).
- No new tickets filed; the coordinator files any follow-ups.

## Try it

Not user-facing (Design: none; nothing a user sees changes). No preview, no walkthrough, no browser checks.

## Process

- No child sessions or terminals started; no `hc kill` needed.
- No `docket question`, `hold`, `release` or `go` run on the real repo; no ticket status changed.
- Scratch probe and logs are outside the worktree (`/tmp/ivw/`).
- Commits are local; not pushed; no PR opened.

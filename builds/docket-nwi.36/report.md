# docket-nwi.36 build report

## What changed

- `crates/docket-cli/src/output.rs`: use the current design decision to decide whether a ticket needs a design round. Choice and confirmation questions no longer remove a waiting design round from the slot line. A pending design pick still does, and terminal `docket ready --go` now says why.
- `crates/docket-cli/tests/slots.rs`: exercise real commands in scratch repos. Choice and confirmation preserve the whole ranked line and `waiting_for_slot`. A design pick removes the ticket, retains `pickup: needs_design` and `why: pending` in ready JSON, and withdrawal returns the ticket to the line.

## Evidence

- Before the fix, `cargo test -p docket-cli --no-default-features --locked --test slots waiting_design_round_in_place` failed both regressions: the ticket under question disappeared and the second ticket moved to first. The new terminal-output test failed because the explanation was absent. The design pick and withdrawal assertions already passed before the text change; they guard existing behavior.
- After the fix and base update, `cargo test -p docket-cli --no-default-features --locked --bin docket --test slots --test read --test contract` passed: 23 bin, 70 slots, 2 read, and 3 consumer-contract tests. Focused Clippy on those targets passed with `CARGO_BUILD_WARNINGS=deny`. `docket check` in the ticket checkout returned valid with no errors and 50 warnings.

## Review notes

- **Standards:** Fixed the final gate's Clippy finding on the first attempt after updating main: the two fixture reads now use typed rows instead of `serde_json::Value`. No open findings.
- **Spec:** The existing pending decision and open owner-step check still exclude those tickets. The CLI tests confirm choice and confirmation keep their place and withdrawing a design pick restores eligibility. No changes to core slot transitions or ranking.
- **Risk:** The load-bearing fact is that `design_wait` already maps a live design pick to `pending`. The real CLI tests exercise that path both before and after withdrawal. No fields or values changed in the ready JSON contract. No changes to question storage, replay, merge approval, or the slot collision model.

## Final gate

- Implementation `a24b33ab721eee20ab005a1e330ab47dee19c81b`; clean merge of cached `origin/main` at `f8e364126ac4675e58befc9342632ba623d49a88` in `cf404092307b801669066acf9e3854bf6deb3dc2`; typed fixture fix and passing HEAD `d42f403fbcd7291fd400a62233cb5c225d82ab60`.
- From `~/dev/utils/docket`: `timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.36 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Terminal `t6vv` exited 0: `check_gate docket-nwi.36: ok` and `gates fix/docket-nwi.36-question-line: ok`. `gates.json` records that command against `d42f403f`. Its cached base field advanced to `789724f366defaddba99ff5bf38ef57c21681bc4`; the tested build HEAD did not change. No further base update attempted.
- No product work remains in this build. No child agent sessions or preview windows were started. Finished command terminals: `t67h`, `t67y`, `t67z`, `t6tw`, `t6v2`, `t6vr`, `t6vv`.

## Try it

With the built CLI, run `docket ready --go` in a repo with a pending design pick. The ticket says: `Out of the slot line: waiting for the owner to pick a design.` In `docket ready --go --json` the same ticket still reports `needs_design` with `why: pending`. No browser preview or recording applies to this CLI check.

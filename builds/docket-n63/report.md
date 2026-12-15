# docket-n63 — design proposal records and verdicts

Ready for coordinator review. Branch `feat/docket-n63-design-proposal`, head `3e6196d49d835e6b362a615e80e74310e2079f57`. No push, PR, install, real owner action, ticket close or scratch terminal. `tickets/docket-n63.md` was untracked on arrival and is untouched here. Ticket claimed in main. Main `docket check`: valid, 0 errors, 31 unrelated warnings.

## Rollout first

Upgrade all strict readers (installed CLI, running window, callers of `question ls` including the merge guard) **before creating any design in a real store**. In a temporary clone the older installed docket exited 2 on both `question show DESIGN --json` and the entire `question ls --json`: `unknown variant design, expected one of confirm, choice, multi, text`. Before creation, ordinary choice show and list output matched byte for byte across old and new binaries. No design written to the real repo. Window review and image loading belong to slice 2; do not start real approvals from this CLI slice.

## Changes

- `339c50a` core reader, canonical SHA-256, replay, locked current-chain verdict, show output and exhaustive window filter. `a2cb7a6` CLI flags and tests, help/skill and specs. `924920b` shared-store-only designs, strict metadata and 16-image cap. `a4e9ab2` atomic corruption fixture. `3e6196d` pure forge helpers. Integration merges `1c1c5f5` and `dbc3bea` through `3bbaae8`.
- Reused the question FSM and publication lock. Owner picks and written answers bind their evidence revision. Supersession uses links, not timestamps. Only `question show --json` adds `design_approved`, `proposal`, `approved_option` for designs. No merge predicate, dispatch, dependency, or styling change.
- Coordinator-authorized scope: `crates/docket-cli/src/catalog.rs` flags/help, `src/args/tests.rs` routing (default help and fixture unchanged by agreement), `crates/docket-window/src/answered.rs` one exhaustive choice filter arm only, `crates/docket-core/src/forge.rs` two pure helpers plus tests. Coordinate with docket-of9 on question read paths and pull/forge identity; no pull module edits here.

## Review against 25796ccbf41430efa1c2eb5e096614ccf742cb31

- Standards: retained state machine and separate verdict refusal table. Initial gate caught disallowed `fs::write` in a test and host details outside forge. Fixed with staged rename and forge helpers; no lint exemptions. No open findings.
- Spec: fixed missing viewer count limit, proved 16 allowed and 17 refused. Tested duplicate keys, mismatched mappings, invalid URLs, evidence order, stale cards, request/add/re-answer, agent refusal, text, multi-pick, Neither and supersession. No open slice-1 findings.
- Risk: found legacy tracked fallback could supply a design answer. Reproduced, rejected it at store decode (including migration) and added a regression. Explicit null design metadata cannot relax ordinary strict replay. Tested broken links, cross-ticket links, cycles, forks, withdrawal, and superseded reopen. No open critical/important findings. Role remains a local assertion, not authentication; anyone with arbitrary access to the shared store or owner flag is outside this trust boundary. Image checks are structural only, not content/availability checks. No browser, window, dispatch or pull review evaluation in this slice.

## Try it

From `/home/rpmessner/dev/utils/docket-designproposal`:

```sh
nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --locked -p docket-cli --no-default-features --test questions design::
target/debug/docket question new --help
```

Expect nine design tests passing in isolated temporary stores with temporary HOME, and help listing `--design-options` and `--supersedes`. The linked checkout reads false → true (Blue) → false (reopen) → false (Neither) → false (replacement). A separate scratch clone probe with `git clone` and a linked worktree returned `design_approved:true`, `approved_option:Blue`, proposal `ac4cb04b489ba5008c65fe16c735cdd6ad36ee624f1d1eb5a19e15f7b21baf9f`. No preview unit, owner, URL, database, seed, recording or walkthrough: CLI only.

## Evidence and final gate

Initial red cases: unknown design kind on fixture replay, unknown CLI flag, tracked fallback and excess images accepted. All green after fixes. Existing question file byte round trips and merge closure passed. `python3 -B -m unittest discover -s .agents/skills/verify-merge`: 2 passed. Full external verifier on final head: `441 file sets (3 approve, 202 invalid), 136 command checks (55 conservative denials); 0 discrepancies` (exit 0).

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Full output in worktree `target/n63-gate.log`; verifier `target/n63-verify.log`. Rust test summaries including the boundary rerun: 596 passed, 0 failed, 0 ignored. Final output:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (600 tests, 0 expectations)
Ran 10 tests in 0.328s
OK
```

# docket-odc report: `docket stalled` accounts map work as `map`

Status: complete. Final gate passed at HEAD `f951165f`.
Retained copy: /tmp/docket-odc-report.md (the required path under builds/docket-odc/ was refused by the shell guard; see Blocker).

## Blocker

The bash command that writes ~/dev/utils/docket/builds/docket-odc/report.md was refused by the guard with:
"BLOCKED: Owner action or unclear target: ask the owner through a docket question."
The refused command also contained the `git rev-parse`/`status` checks, the `mkdir`, and the `hc send t2j6 "[docket-odc report] ..."`. None of it ran. The report has not been delivered to the coordinator. No accepted form was offered, so I did not retry or route around it.

## What changed

Go tickets with a `wayfinder:*` label (the set docket-pvj's `map_work` checks) are now accounted as kind `map` in `docket stalled --json`, not `stalled` with "Nothing is working on this". The `map` field names the nearest ancestor labelled `wayfinder:map`; with no such ancestor the field is omitted.

- `crates/docket-core/src/stalled.rs`: `Accounted::Map { map: Option<String> }` (serialized as `kind: "map"`, `map` skipped when absent). Resolution order in `account_at`: direct evidence, then slot wait, then map, then blockers. `map_epic` walks parents with a cycle guard. `problem()` returns none for `Map`, so the human report no longer counts it. Dependants blocked by map work show `waiting for map work`.
- `crates/docket-core/src/stalled/ledger.rs`: a display helper keeps the window's Go ledger showing map work as before (the idle Stuck row). Coordinator confirmed option (a): no visible change here; the window row is a follow-up under a design label.
- `crates/docket-cli/src/stalled/board.rs`: `Map` added to the no-op arm of attention recording.
- `README.md`, `docs/specs/docket.md`: documented the `map` accounted kind.

## Commits

- `617148f6` feat(docket-odc): account map work as kind map
- `f951165f` docs(docket-odc): document map accounting in stalled

Branch `fix/docket-odc-stalled-map`. Not pushed. No PR. Worktree clean.

## Evidence

- TDD at the CLI seam: `wayfinder_go_accounts_as_map_naming_its_epic` (crates/docket-cli/tests/pickup.rs) failed first with `left: "stalled" right: "map"`, then passed. Covers: research ticket under a `wayfinder:map` epic → `map` with the epic ID; research ticket with no ancestor → `map` without ID; unlabelled Go ticket → still `stalled`.
- Ledger unit test `map_work_keeps_the_idle_display_in_the_ledger` passes.
- Focused suites green: docket-core lib; docket-core and docket-cli `stalled`, `pickup`, `graph`, `go`.
- `cargo fmt --all --check` and workspace clippy (warnings denied) clean.
- Final gate, under `gate.lock`, from the main checkout: `gates fix/docket-odc-stalled-map: ok`, exit 0, HEAD `f951165f`.
- Per-command gates recorded in order under the same lock, HEAD `f951165f`: `gates fix/docket-odc-stalled-map: ok`, exit 0:
  1. `nice -n 19 env CARGO_BUILD_JOBS=3 /usr/sbin/mise exec -- cargo fmt --all --check`
  2. `nice -n 19 env CARGO_BUILD_JOBS=3 CARGO_BUILD_WARNINGS=deny /usr/sbin/mise exec -- cargo clippy --workspace --all-targets --all-features --locked`
  3. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 INSTA_UPDATE=no /usr/sbin/mise exec -- cargo test --workspace --locked`
  4. `nice -n 19 /usr/sbin/mise exec -- cargo deny --locked check`
  5. `python3 scripts/lint_floor.py guard/lints.floor.toml Cargo.toml`
  6. `scripts/guard-text.sh`
  7. `python3 -m unittest discover -s scripts -p "test_*.py"`

## Review notes

Standards:
- Fixed: clippy `too_many_lines` in `account_at` (direct/slot/map folded into one `early` resolver) and in `ledger_row` (display helper; `if let` shortened). No `#[allow]` or `#[expect]` added.
- Open: none.

Spec:
- Met: Go `wayfinder:*` ticket under a map → `accounted.kind` `map` with the map ID; no ancestor → `map` without ID; unlabelled Go ticket unchanged.
- Met: pickup rules, capacity and wakes untouched.
- Unverified: the window's Go ledger (kept as before by design; follow-up is the coordinator's).

Risk:
- Wire format: additive only (`kind` value `map`, optional `map` field). Consumers that match only `stalled` stop seeing map tickets there, which is intended.
- Public API: `Accounted` gains a variant; exhaustive matches compile (gate green, including the window crate).
- Persistence, concurrency, shared config: none touched.
- Residual: a map ticket with a stalled blocker is accounted `map` and no longer propagates the blocker's stall to its own row. The blocker still reports on its own row. Same trade-off as `waiting_for_slot`.

## Remaining work

- Deliver this report to `builds/docket-odc/report.md` once the owner approves a path (blocked above).
- Coordinator follow-up: window "Map" ledger row (design label).

## Try it

No user-facing change in this build (Design: none; no browser checks), so no preview, walkthrough or recording.

## Herdr and cleanup

No child sessions and no `hc` terminals started. Nothing to kill. Scratch: /tmp/odc_gate.log, /tmp/odc_gate_split.log, /tmp/odc_head_stalled.rs, /tmp/docket-odc-report.md.

# docket-p9m.14: verify carried approval

## What changed

`.agents/skills/verify-carry/SKILL.md` documents the invariant, bounds, sync commit, and negative control. Its offline runner calls the real Rust `carry` with generated `Graph` inputs, then runs real Git and CLI fixtures. No product code changed relative to integration tip `9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc`.

`crates/docket-core/tests/carry_model.rs` checks 8,421 spines of up to three links, 38,091 length-65 cases covering each approval distance and each single fault position, and 150 visual path cases. The oracle checks the nearest approved endpoint, each link's parent shape, base-line membership and clean merge tree, the 64-link limit, and visual overlap.

## Evidence

Run from the worktree root:

```sh
timeout 600 bash .agents/skills/verify-carry/verify-carry.sh
```

- **Seeded failure (`t44f`, exit 101).** With the tree-mismatch check temporarily removed, the one-link model trace had an edited `H0` and approved first parent `H1`. It expected no carry and got `Ok("H1")`. The real Git case `a_merge_with_one_extra_edit_is_stale` also failed. The scratch edit was removed.
- **Restored run (`t44g`, exit 0).** All 3 model tests, 14 Git carry tests, and 27 CLI receipt tests passed. The Linux Bubblewrap system-attributes fixture ran and confirmed `Stale` and `NoCarry::Conflict` even when ordinary Git produced a clean merge. The CLI fixture checked the `approval_carried` reason and the earlier `approved_head`. No new counterexample appeared within the checked scope.
- Focused Clippy, `bash -n` on the runner, and `docket check --json` passed. Docket reported existing workspace warnings but no errors.

## Review notes

- **Standards: ready.** Reviewed against the brief base `9a9b2936` and isolated the ticket diff against `9d4c274f`. Fixed the model's `Result::ok` conversions without lint suppressions. Focused Clippy and the full gate passed. The brief-base diff flags two trailing blank lines in incoming integration briefs; the ticket diff is whitespace-clean. Standalone `shfmt` was unavailable on this checkout's mise configuration; runner syntax and execution passed.
- **Spec: ready.** The projection checks the design pack's clean-chain property, with real Git and CLI fixtures at the boundaries. The seeded edit fails for the expected verdict, not for a compile or setup error. The model does not exhaust arbitrary Git histories, multiple faults on longer spines, or ref and receipt races. No live merge, browser check, or child agent session ran.
- **Risk: no product changes.** The patch adds tests and a runner only. It changes no persistence, wire format, public API, shared configuration, or concurrency. The system-attributes fixture is Linux-only.

## After #429 merges

The local model still checks a necessary condition. The CLI will also read the exact GitHub base ref once for a locally valid carry and use local objects to check that **every** carried second parent is on that ref's first-parent line. Cached-only membership then yields `stale`; an unreadable live pin or missing local history yields `unavailable`. Refresh the skill's sync record after adding the new CLI fixtures to its coverage description and checking the live-ref step. The check does not fetch or pin the base atomically at merge time.

## Final gate

Commits: `0199cf2e` (restored WIP), `5db7cece` (integration merge), `6e174e42` (finished skill). Passing HEAD: `6e174e422ad96b2e91ca3ab27dbd11e90091bab3`.

From `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.14 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.14 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Both returned exit 0. The second command reused `builds/docket-p9m.14/gates.json`, which records the one gate at the passing HEAD.

```text
check_gate docket-p9m.14: ok
gates feat/docket-p9m.14-carry-proof: ok
```

No work remains in this ticket's scope. The branch is clean and unpublished. Command terminals `t445`, `t447`, `t44b`, `t44c`, `t44f`, `t44g`, and `t44h` have exited.

# docket-n0r.18 — Approval on planning pulls

A planning pull with no local or cached `loop.md` now counts the owner's approval at the pinned head. Only a successful Git lookup with no entry means “no record.” Symlinks, trees, unreadable blobs and unparseable stage lines still refuse. A risky skip still refuses when review applies, unless review covers the head.

## Readers

- `blob` in `crates/docket-core/src/pull/merge_types.rs` distinguishes an absent entry from a failed lookup or invalid blob. `records_copy` returns no record for either a missing ref or a missing path in the selected ref. Ref selection and local-file precedence are unchanged.
- `review_skip::read` treats no record as `Skip::Settled` and a read failure as `Skip::Unreadable`. The stage-log parser and review rule are unchanged.
- `Stages::load` treats no record as empty evidence: it cannot satisfy gate or review requirements. A read failure still returns no usable stages. Neither case grants approval by project type or settings.
- `factory_doc` still makes the factory policy unavailable if its YAML blob is missing or unreadable. A valid cached factory and numbered records ref still work; the existing receipt test covers both.

## Evidence

- **RED:** `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-cli --no-default-features --locked --test receipt owner_approval_counts_on_a_planning_pull_with_no_cached_loop` failed with actual `review_skipped`, expected `owner_approved`. The same test passed after the production change. Logs: `/var/tmp/docket-n0r.18-red.log` and `/var/tmp/docket-n0r.18-green.log`.
- **GREEN:** `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-cli --no-default-features --locked --test receipt`: 66 passed, 0 failed. The planning pull stays `missing` without a receipt. Cached symlink, tree, invalid UTF-8 and invalid stage JSON all refuse. A cached risky skip without a covered head refuses; a passing review at the head settles it.
- **Live #643:** The coordinator ran `~/dev/utils/docket-worktrees/docket-n0r.18-records-approve/target/debug/docket pull show https://github.com/rpmessner/docket/pull/643 --json` from `~/dev/utils/docket` with authorized `gh`. The installed binary said `review_skipped` at the same time. The worktree binary exited 0 and printed:

```json
{"version":1,"pull":"https://github.com/rpmessner/docket/pull/643","head":"ca751ec11c4fbd5942bab0e1ca8670d2b05d031c","approved":true,"approved_at":"2026-12-27T19:33:59.72723712Z","reason":"owner_approved"}
```

## Review notes

- **Standards:** The first two gate attempts caught `Result::ok`, `fs::write` and `unreachable!` lint violations. Fixed with explicit result matching and lint-safe fixtures. Workspace Clippy passed on the final diff. No open findings.
- **Spec:** The change is limited to missing cached log entries. The CLI exercises both the planning approval and the existing fail-closed cases. No open findings.
- **Risk:** An absent path does not manufacture gate or review evidence. The receipt tests prove the owner receipt still matters and the malformed-path controls still refuse. A separate scratch Git probe showed that a missing subtree object makes `ls-tree` exit 1, not return a successful empty result. JSON and receipt formats are unchanged. No browser check was required; no merge was attempted.

## Final gates

Recorded from `~/dev/utils/docket` by `closeout.py gate` at passing HEAD `bd91249e803b8e91fa972fa1255cd9ed68db4ab4`, in this order:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh
python3 -B -m unittest discover -s .agents/skills/verify-merge
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"
```

All three exited 0. Closeout printed `gates fix/docket-n0r.18-records-approve: ok`. Receipt: `~/dev/utils/docket/builds/docket-n0r.18/gates.json`. Terminal log: `/var/tmp/docket-n0r.18-gate-r3.log`. `docket check` also reported `valid: true` with no errors.

Commits: `e717a59c`, `7012bb2f`, `bd91249e`. Worktree is clean. No build work remains; publication belongs to the coordinator. Scratch terminals (all exited): `t9pv`, `t9px`, `t9q1`, `t9q4`, `t9r6`, `t9r9`, `t9t6`, `t9t8`. No child pi sessions or windows were opened.

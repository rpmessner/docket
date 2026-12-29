## Summary

Tickets: docket-n0r.18

A planning pull with no local or cached `loop.md` now counts the owner's approval at the pinned head. Only a successful Git lookup with no entry means “no record.” Symlinks, trees, unreadable blobs and unparseable stage lines still refuse. A risky skip still refuses when review applies, unless review covers the head.

### Readers

- `blob` in `crates/docket-core/src/pull/merge_types.rs` distinguishes an absent entry from a failed lookup or invalid blob. `records_copy` returns no record for either a missing ref or a missing path in the selected ref. Ref selection and local-file precedence are unchanged.
- `review_skip::read` treats no record as `Skip::Settled` and a read failure as `Skip::Unreadable`. The stage-log parser and review rule are unchanged.
- `Stages::load` treats no record as empty evidence: it cannot satisfy gate or review requirements. A read failure still returns no usable stages. Neither case grants approval by project type or settings.
- `factory_doc` still makes the factory policy unavailable if its YAML blob is missing or unreadable. A valid cached factory and numbered records ref still work; the existing receipt test covers both.

## Try it

After install, `docket pull show https://github.com/rpmessner/docket/pull/643 --json` should say `"reason":"owner_approved"` for the head you approve (today it says `review_skipped`).

## Evidence

- **RED:** `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-cli --no-default-features --locked --test receipt owner_approval_counts_on_a_planning_pull_with_no_cached_loop` failed with actual `review_skipped`, expected `owner_approved`. The same test passed after the production change. Logs: `/var/tmp/docket-n0r.18-red.log` and `/var/tmp/docket-n0r.18-green.log`.
- **GREEN:** `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-cli --no-default-features --locked --test receipt`: 66 passed, 0 failed. The planning pull stays `missing` without a receipt. Cached symlink, tree, invalid UTF-8 and invalid stage JSON all refuse. A cached risky skip without a covered head refuses; a passing review at the head settles it.
- **Live #643:** The coordinator ran `~/dev/utils/docket-worktrees/docket-n0r.18-records-approve/target/debug/docket pull show https://github.com/rpmessner/docket/pull/643 --json` from `~/dev/utils/docket` with authorized `gh`. The installed binary said `review_skipped` at the same time. The worktree binary exited 0 and printed:

```json
{"version":1,"pull":"https://github.com/rpmessner/docket/pull/643","head":"ca751ec11c4fbd5942bab0e1ca8670d2b05d031c","approved":true,"approved_at":"2026-12-27T19:33:59.72723712Z","reason":"owner_approved"}
```

## Merge Danger

**Door:** two-way

**Blast Radius:** small

A merge guard: it narrows one refusal to a missing log entry. A symlinked, unreadable or malformed log still refuses, and a missing log grants no gate or review evidence. Formats are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

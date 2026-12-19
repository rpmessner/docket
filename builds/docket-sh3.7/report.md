# docket-sh3.7 report: owner records leave .git/docket

Status: done. Suite 60/60 binaries pass, verify-merge exit 0, locked gate ok at HEAD a9ebb736e103f097256f49daefdbb5675c3e86bc.

## Summary
- Owner records (go, hold, kept, migrated, build-limit, approvals, questions, steps) live in `<data>/docket/records/<repo>-<key>/`. The key is a hash of the canonical Git common dir, so worktrees share one folder and repositories never do. Folders are 0700 and files 0600 whatever the umask.
- Migration: `.git/docket` stays authoritative until the repo migrates. Migration copies each record, reads every copy back, writes `.moved-from-git`, then removes the originals. It is idempotent and refuses symlinks. Only owner commands (`--owner`, via `migrate_if_checkout` in CLI dispatch) and the window migrate.
- Test processes never resolve the real data dir: `owner_records::data()` routes to a per-process temp dir when `cfg!(test)`, `DOCKET_TEST`, or a cargo test/build binary (`target/<profile>/deps|build`) is running. `target/<profile>/docket` (cargo run) keeps its normal XDG dirs; unit test `only_cargo_test_and_build_binaries_are_test_processes`.
- Product fix for the last failing test: `pull::prepare` refuses a send-back directory inside the watched checkout. The sent-back test put its data root inside the checkout, so the write was refused and surfaced as `pending`. Test now keeps the data root outside the checkout (`data_dir`), via a `fixture_in`/`run_in` helper that threads the data root through.
- `docket guard paths --json`: `legacy_git_common`, `owner_records`, `owner_record_names`.
- Mode helpers live in `docket-platform::private_fs` (boundary test keeps `std::os::unix` out of docket-core).
- Clippy clean across the workspace; no `#[expect]`/`#[allow]` added (text guard baseline is 0). `store_checked` (test accessor) returns `Result`.

## Evidence
- `cargo test --workspace --no-fail-fast`: 60 binaries `ok`, 0 failed, 0 errors. `~/.local/share/docket/records` does not exist afterwards.
- `python3 -B -m unittest discover -s .agents/skills/verify-merge`: 3 tests OK.
- `verify-merge.py ~/dev/dotfiles/agents/claude-hooks ~/dev/utils/skills/pi/house-guard/index.ts`: exit 0. Linked model 4032 states (338 approve), 0 mismatches; docket 41 receipt cases, 0 mismatches; Python/shell/Pi switched; 441 file sets, 137 command checks, 0 discrepancies.
- Locked gate (`closeout.py gate docket-sh3.7 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`): `gates feat/docket-sh3.7-owner-records: ok`. Closeout gate list: that single command, passing at HEAD a9ebb736.

## Review notes
- Standards: fmt clean; clippy `--workspace --all-targets --all-features` clean; text guard clean; lint floor and deny passed in the gate.
- Spec: records move, migration with read-back, 0700/0600 with a test, guard paths lists the new place, leak check, verify-merge. Done.
- Risk (persistence): migration covered by `owner_records` tests (read-back, idempotent, symlink refusal, no owner records left in `.git/docket`, modes). Deliberate expectation changes: `receipt.rs::tracked_overlap...` expects `missing` for a receipt planted in `.git/docket` after the owner store exists (never read); `work_approval`/`commands.py` snapshots ignore `.moved-from-git` and data-root directories created on first access.
- Open (not in this build): messages, filers and notices stay in `.git/docket` (not owner records). `agent_user.py` hardens the legacy `git_common/docket`; the new folder sits under the data dir it already hardens, so no change there. Verify with `agent-user check` in the agent-user build.
- Known deviation: the spec said "refuse"; test processes instead route to a private temp dir (about 426 unit tests have no data dir). The real dir is never touched.

## Try it
Not user-facing. No preview unit. No walkthrough.

## Commits
Branch `feat/docket-sh3.7-owner-records`; merges of cd47da01, b092a32d and 453743d6 are clean; HEAD a9ebb736e103f097256f49daefdbb5675c3e86bc; working tree clean.

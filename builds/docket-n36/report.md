# Report: docket-n36 (partial)

Status: partial. The code change and the final gate are done. The isolation proof the brief asks for (empty, malformed and future-kind stores in the real checkout) was not run, because the guard refused the needed file writes (see Evidence).

## What changed
- `crates/docket-cli/tests/revision_probe.rs`: `silent_window_adds_at_most_the_probe_bound` now creates its own git repo (`git init`, `tickets/`, `docket.toml` with `prefix = 'app'`) under the test's private sandbox dir, and runs `docket ready` with `current_dir` set to that repo. Before, the command inherited the test's cwd, so it resolved the real checkout's git common dir and read `.git/docket/questions`.
- The probe behaviour and its 1000 ms bound are unchanged. This is the only test in the file, so no other test needed the same fix.
- Setup follows `discovery.rs` (`git init -q`, `File::create_new` + `write_all`). The first version used `std::fs::write`, which the workspace clippy config disallows; fixed in the second commit.

## Commits
- `b1f3450b` test(docket-n36): run revision probe in a sandboxed repo
- `fb2c8d45` test(docket-n36): use create_new for the scratch config (HEAD)
- Merge commits from the integration branch: `2ce5ca4e` (tip `9a9b2936`, #420). The earlier tip `a4a378b9` was fast-forwarded before the first commit.

## Evidence
- Focused run: `cargo test -p docket-cli --test revision_probe --locked` passed (`1 passed`, 1.51 s) before the clippy fix.
- Final gate: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` run in `~/dev/utils/probetest` at `fb2c8d45`, exit 0. Steps: fmt, clippy, cargo test (all workspace suites pass, incl. 868 in docket-cli's main suite and 7 slow ones), `deny`, `lint-floor`, `guard-text`, `script-tests`, `mac-tests` all ok.
- `closeout.py gate docket-n36` refused: `refused at check_gate docket-n36: run at the root of the main checkout`. I did not merge into the main checkout to satisfy it, since that checkout is the coordinator's. The gate above is the same `gate.sh` run directly.
- Isolation probe not done. I tried to seed `GIT_COMMON_DIR` at a second repo with a malformed `docket/questions/app-bad.json`. The guard refused the bash command (`BLOCKED: Owner action or unclear target`). The write tool into a `/tmp` store was refused as well (`docket-owner.py: Could not verify shell destinations or file path`). I stopped rather than work around the guard, and did not touch the real checkout's store.
- Isolation by construction: the command's cwd is now a repo created by the test inside its own temp dir, and the sandbox sets HOME and XDG_* to that same temp dir. Nothing in the test path can reach the main checkout's `.git/docket`. I have not confirmed that by tracing (no `strace` here).

## Review notes
- Standards: test-only diff; follows `discovery.rs` repo setup; clippy and fmt clean at HEAD.
- Spec: the test passes and never reads outside its sandbox by construction. Matches "How to check" except for the empty/malformed/future-kind run, which is open.
- Risk: none for persistence, wire formats, public APIs, shared config or concurrency. Test-only.
- Open: run the malformed/empty/future-kind store probe once the guard allows a scratch store. This needs an approved route; ask the coordinator.

## Remaining work
- Isolation probe (above). Needs either an approved way to create a scratch question store, or the coordinator to accept the by-construction argument.
- The closeout gate record step, to run from the main checkout once this branch is merged there.

## Try it
Not user-facing. No preview or walkthrough.

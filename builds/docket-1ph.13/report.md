# docket-1ph.13 — partial: known base gate failure

## What changed

Issue chat focus now resolves the same desktop search path as coordinator Start once per focus request and reuses it across adoption retries. Local and remote issue chats both use that path. Machine and paired focus use the same `agent.focus` command builder and keep their existing desktop path and app-running check. Linux still uses inherited PATH. A missing `herdr-app` reports that it could not be found; a running executable that cannot focus still uses the existing “Open Herdr and try again” message.

Commits: `58c36ca2` (fix and regressions), `76eaf371a0f7d477831489bd6cbf4e435cb0d2ac` (strict UTF-8 in the test harness, final tested HEAD). No push or PR.

## Evidence

- RED, `t696`: with `PATH=/usr/bin:/bin` and the fake `herdr-app` in `$HOME/.local/bin`, the actual window focus runner returned `Err("Could not focus the chat. Open Herdr and try again.")` instead of `Ok(())`. The Linux test feeds the macOS search list from `client_path()`; the macOS branch of the test calls production `focus` directly. The only path change needed was to pass that list to the existing process runner.
- RED, `t69p`: with an empty search directory, the same runner returned the generic focus failure instead of the expected missing-executable diagnostic.
- GREEN, `t6b7`: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib -- issue_chat machines::focus::paired` — 11 passed, including both regressions, issue-chat window input, adoption retry and paired target selection. `docket check` from the main checkout had no errors and reported repo-state warnings.

## Review notes

- Standards: Clippy flagged lossy decoding in the test harness. Fixed in `76eaf371`; the rerun passed Clippy. No open findings.
- Spec: The chat runner uses the same desktop path as Start, and machine and paired focus retain their verified targets and existing preflight. The ordinary focus failure and retry paths passed their tests. Dock/Finder and the real closed-Herdr case remain unverified on macOS.
- Risk: The production change is limited to process lookup and error classification. It does not change the environment of the window process, the retry timing, or target selection. The restricted-PATH regression and existing Linux input test exercise both search modes. The test subprocess avoids invoking an installed system `herdr-app`. No persistence, wire format, shared config, or concurrency changes.

## Final gate and remaining work

From `~/dev/utils/docket`, recorded gate command list: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. Invoked after the final commit in `t6b9`:

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.13 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Format and Clippy passed. Workspace tests stopped at the known base failure `host_protocol_stays_in_forge`, pointing to `crates/docket-core/src/slots/reading/collision_model.rs:341`. No passing gate receipt. Log: `~/dev/utils/docket/builds/docket-1ph.13/gate-fail-2.log`. Stopped as directed; rerun after the base fix lands. Gate terminals: `t6b4`, `t6b9`. Focused-test terminals: `t696`, `t69j`, `t69p`, `t69s`, `t69y`, `t6b1`, `t6b7`. All exited. No child agents or scratch windows.

## Try it

After installing the build on `work_mac`, open Docket from the Dock or Finder, not from a terminal. With Herdr open, choose **Ask about this** on a question. Herdr should come to the front with that chat selected; Docket should show no focus error or **Retry chat** button. Then close Herdr and repeat. Docket should still say “Could not focus the chat. Open Herdr and try again.” No browser preview or recording applies.

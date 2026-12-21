# Build report: docket-p9m.16

## What changed

`docket pull show` reads gate and review checks for the pushed head from the build loop. The latest check of each kind at that head takes precedence over the legacy stage moves. A later gate failure, review finding, or send-back cancels that kind's pass. Checks for other heads do not count. Legacy stage-move evidence still works when there is no matching check. Docket still requires a clean review for personal projects, but not for prototyping. No production verdict or guard changed in this ticket.

When a gate pass names a different `tested` SHA, Docket verifies sk-mar's carry rule using the local Git objects. The history back to `tested` must contain only clean base merges, with the tested tree intact before any final publish-documents commit. That final commit may change only publish-document paths. Missing objects or failed verification do not count as a pass. Checks without a different `tested` SHA need no Git carry proof.

## Evidence

- RED: `cargo test -p docket-cli --no-default-features --locked --test receipt personal_pull_uses_head_checks` returned `missing` instead of `type_personal`. The fixture used a fix round and try-it with check entries at the final head. Before the carry verifier, the same command filtered by `carried_gate` showed false approvals for a changed merge tree, code in the documents commit, and a missing tested commit.
- GREEN: `cargo test -p docket-cli --no-default-features --locked --test receipt` passed all 49 tests. They cover the latest same-head failures and recoveries, off-head entries, skipped review, cached loop records, a verified carried gate, and byte-for-byte production output. The carry fixtures use real Git commits and the CLI uses a local `gh` fixture.
- `docket check` in the main checkout returned `valid: true`, no errors, and four unrelated repository and ticket warnings.

## Review notes

- **Standards:** No open Critical or Important findings. Fixed Clippy findings by propagating Git errors to the verification boundary and using exact path extensions. Boundary discipline kept stage-log decoding separate from the existing verdict table. The reader adds no workflow transitions or lint exceptions.
- **Spec:** No open reader findings. A check for another head cannot supply or cancel the current head's result. The overlap with p9m.15 preserves its live-base corroboration for carried owner approvals. This reader does not carry explicit review checks.
- **Risk:** CLI and real-Git fixture coverage (proof level 4) shows that neither a tree-changing base merge nor a code edit labeled as a documents commit can carry a gate pass. The same suite checks unchanged production JSON, owner approval precedence, protected paths, blockers, and a racing push. The external verifier found zero discrepancies across 79 receipt cases, 5 carry cases, 441 file sets, and 137 command checks. No live GitHub merge was attempted.

## Skills follow-up

The producer writes review passes on `review → try-it` and `review → publish`, but not on `try-it → publish`. If the documents commit advances the head after try-it, the earlier review check does not qualify. A moved-base retry also reruns the gate without writing a review check for the new head. As agreed with the coordinator, the reader keeps requiring a matching review check or qualifying legacy evidence. The missing final-head attestation belongs in skills.

## Final gate

Feature commit `ea553dfd`. Passing HEAD `82c2cfa1cb04aa4377a949b10b575038d84fb762` includes integration tip `3abd2c9bd2920d79f2aa452cbf8727119356c74b`. The worktree is clean.

```sh
cd ~/dev/utils/docket
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.16 \
  --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh' \
  --gate 'python3 -B -m unittest discover -s .agents/skills/verify-merge'
```

```text
check_gate docket-p9m.16: ok
gates fix/docket-p9m.16-check-entries: ok
```

`gates.json` records both commands at exit 0 on that HEAD. Separately, from the build worktree on the same HEAD:

```sh
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 \
  python3 .agents/skills/verify-merge/verify-merge.py \
  ~/dev/dotfiles/agents/claude-hooks \
  ~/dev/utils/skills/pi/house-guard/index.ts
```

The external check exited 0 after the reboot. On an intermediate HEAD the workspace gate passed but the external check reached its 600-second limit. The next queued gate was canceled after the integration tip moved, and the reboot interrupted its replacement before the post-reboot run passed.

No child agents or scratch windows. Finished command terminals: `t478`, `t47v`, `t48k`, `t4b7`, `t4c8`, `t4d8`, and `t4gb`.

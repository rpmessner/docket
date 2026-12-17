# docket-tc8 — paired project sessions

Local Start and Focus request `--pair --focus`. Focus pins the current coordinator with `--expect`. Docket checks both confirmations against Herdr, including when only chat survived. If chat launch fails, Docket shows the reason and tries single-session Focus on the verified coordinator. Chat is not a coordinator candidate or notice destination.

Remote Start, Resume and Fresh request the paired headless reply. Both roles and addresses must match a fresh observation. The remote Coordinator snapshot carries the optional chat address; the action receipt still identifies the coordinator. Remote Focus rechecks the reviewed pair and asks Herdr here to show `machine/chat-id`. Global launches remain single-session.

## Evidence

- Red before implementation: local `coordinator_controls` found no launched chat; remote `start_is_verified_and_never_replayed` got a refusal; remote Focus selected `work_mac/t7` instead of `work_mac/t8`. All passed after implementation.
- `start_live_session` checked the ready notice went to t42 (coordinator), not t44 (chat). `coordinator_failures` checked pinned fallback and visible reason for both failure and incomplete output. Remote tests cover mismatched chat, duplicate requests, chat loss, stale review, global scope and showing the qualified terminal here.
- Final `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Log: `/tmp/tc8-final.log`. Rust test result lines total 983 passed, 0 failed, 0 ignored (includes boundary rerun). Final output:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (991 tests, 0 expectations)
Ran 10 tests in 0.268s
OK
Ran 13 tests in 0.003s
OK
```

Main-checkout `docket check`: valid, no errors, 85 tracker warnings. `git diff --check` clean. No terminals started, no actual coordinator or chat sessions launched. No browser or preview required.

## Review notes

Reviewed against `7bf3993cbaadbeb55ec7bcc79895e4fd5dd5066e`.

- Standards: existing link and navigation machines retain control of actions; no new events or states. Extracted chat lookup and corrected error bindings after the first Clippy run. No open findings.
- Spec: fixed an Important gap in `connection/start.rs`: successful but incomplete output could skip coordinator fallback. Added a failing fake-launcher case, then reran the gate after fixing it. Start remains the entry point with neither running, per coordinator clarification.
- Risk: `remote/coordinators.rs` keeps chat optional and includes it in the reviewed version. The fake launcher returning a different chat was refused. Removing chat changed the version and produced the warning. No receipt schema, notice protocol or new remote action. No open Critical or Important findings for agreed scope.
- Follow-up requested by t1fx: remote Focus remains navigation only. If chat is absent it opens the coordinator with a warning rather than starting remote chat. File remote chat recovery separately. Real tab names, live launcher behavior and cross-machine desktop focus are for owner trial, not tested with live agents.

## Try it

On a project with neither running, press **Start coordinator**. Expect to land in **chat** beside **coordinator**. Close only the local chat and press **Focus**: expect chat to reopen and take focus without a second coordinator. On another machine use **Start**, then **Focus**: expect that machine’s chat shown here. With its chat gone, refresh and Focus: expect the warning and its coordinator here.

## Commits

- `54a3dbabc1ced5ede40e8fe964a47218596d6516` local pairing
- `ae4d0835b2dd99e28539555b24d88dccde87f192` remote pairing and navigation
- `6076cebb6857bc512b5ac9c52aa05aed73b6e78b` incomplete reply fallback

Clean worktree on `feat/docket-tc8-paired-sessions`. Not pushed.

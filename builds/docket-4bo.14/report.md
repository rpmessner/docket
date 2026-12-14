# docket-4bo.14 — Answer questions on work_mac

Implemented on `feat/docket-4bo.14-far-answers`. Required gate passed. **Open checks:** the separate external merge-policy comparison failed, and the owner trial on work_mac is outstanding. No push, PR, merge to main, install, live far command or owner-window interaction. No scratch terminals or desktop windows to retire.

The branch includes integration through `4cd4dfc` (PRs 129 and 130). Clean worktree. Commits:

- `aa5a7b1` — owner-only act, lookup and retirement; question publication evidence; typed adapter and CLI tests; wire examples in `docs/specs/remote.md`.
- `26c10f8` — shared answer controls, local drafts and pending requests, action table, reconciliation, rendered checks.
- `d7cb2fa` — review fixes for stalled input, publication guard, notice eligibility, incomplete reads, save failures and retirement test.

## Try it

1. On work_mac install the same revision in the docket checkout: `cargo install --locked --path crates/docket-cli --no-default-features --force`. Make sure Herdr and all readers of the project use that executable. **Update older readers first:** new remote history entries carry `remote_id`, which older strict readers may reject. No far window is needed.
2. In an already configured disposable `repos` checkout on work_mac, replace `TICKET` with a real scratch ticket and run `docket question new --ticket TICKET --kind text --title 'Window trial' --ask 'Which colour?' --evidence TICKET`. Keep the returned question ID. No browser, preview service, database, seed server, recording or walkthrough applies to this native GPUI app.
3. Here use the coordinator's matching default-feature build. Open `docket ui`, click work_mac → Questions, find Window trial and type Blue. Interrupt the network connection, not Herdr. Expect Not connected and Draft kept here, without Send answer. Restart the window, reconnect and select work_mac. Blue should still be there.
4. Click Send answer and interrupt the link mid-send. If the reply already arrived, expect Confirmed; use Change answer or a second disposable question for another attempt. Otherwise expect Sent, not confirmed. Restore the link and click Retry. A saved answer shows Confirmed with the far time. If the request never arrived and the question is unchanged, only then does Send again appear. Click it once. `docket question show QUESTION_ID` on work_mac should show one answer for that attempt. A failed notice is separate; Resend should not add an answer.
5. For a changed card, type a draft on another disposable question, then set it aside from another owner window and refresh here. Compare the current and previously reviewed cards and the draft; review before resubmitting. Pull requests and Go remain read-only.

## Evidence

- The scratch CLI test `overview_and_owner_actions` passed headless and in the workspace: all five operations, required owner flag, duplicate original, changed payload, stale version, unsupported operation, lookup, retirement before late act, no extra history on notice resend. Crash simulation restores the durable pending reservation after the real question write and restarts the CLI, not a process kill. Recovery requires the exact marked post-image and reports unknown delivery. If publication cannot be proved the ID stays pending.
- Core `lost_reply_and_retirement_survive_reopening`, `far_client_enumerates_only_three_verbs`, question approval closure and local round trips passed. The recording fake sees only snapshot, act --owner and retire. No real work_mac or live notice tested.
- `cargo test --locked -p docket-window --lib machines::` with `DOCKET_MACHINE_SHOTS=/tmp/docket14-final` passed **7/7**. Inspected `/tmp/docket14-final-review.png` and the narrow changed card. Individual captures: `/tmp/docket14-final/{658,1198}-{draft,sent,unconfirmed,confirmed,refused,changed}.png`. The rendered test reloads the answer store mid-draft and mid-send, checks retry stays hidden until absence and compares the serialized retry with the original. The second test checks pending vs absent after changed evidence and lost retirement reply. Window tests drive fixtures, not live transport.

## Standards

Reviewed against `433c5f7648ada2bbb62aa784a9071d7b8558e08c` in this session. Fixed: `remote/actions.rs` exceeded 100 lines in `execute`; extracted `saved_notice`. Replaced untyped JSON with structs and enums. `machines/action.rs` uses `docket_fsm` with explicit refusals and checks all 80 state/event pairs. The state-machine skeleton makes checked absence a distinct retryable state. No lint exceptions or protected changes. README and Navigation ticket changes come from integration only.

## Spec

Fixed: `machines/decisions.rs` now retains the pending request if saving confirmation fails, and `machines/transport.rs` rejects ambiguous duplicate rows and recognizes an old read-only CLI. `question/delivery.rs` preserves uncertain vs failed delivery. Reuses the local controls; disabled sends depend on fresh question data. The owner network trial remains unverified by design.

## Risk

The safety fact is that every retry competes for the same durable reservation; a committed answer is identified by its history ID **and** resulting version, never text alone (`remote/actions.rs`, `question/store.rs`). Scratch CLI proof: `test tests::overview_and_owner_actions ... ok`. Fixed a potential blocked stdin write past the deadline in `herdr.rs` and cross-context editor reuse during GPUI capture in `machines.rs`. Real SSH timing, workstation configuration and terminal delivery remain for the trial. A store reset isn't absence. A crash with no provable outcome can leave a request unconfirmed indefinitely.

**Open, separate from the green gate:** `.agents/skills/verify-merge/verify-merge.py` with the installed dotfiles hooks and Pi house guard reported `437 file sets (12 approve, 201 invalid), 136 command checks (0 conservative denials); 573 discrepancies` (`/tmp/docket14-verify.log`). Direct Python and wrapper/Pi results disagreed throughout, even for ordinary non-remote fixtures. Rust question tests passed. I did not establish the cause, change external policies, or claim equivalent enforcement. Coordinator notified; please track this comparison separately.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited **0**. Full output: `/tmp/docket14-gate.log`. `git diff --check` clean; `docket check` in main reported `valid:true`.

```text
test result: ok. 298 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 16.58s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (492 tests, 0 expectations)
Ran 10 tests in 0.314s
OK
```

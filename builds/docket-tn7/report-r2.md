# docket-tn7 · Chat about this · Inline

Added a ticket chat action to the reader, question, step and pull request action rows, locally and on supported far projects. A live chat shows Open chat and Live or Idle. The same ticket shares one in-flight request. Retry chat preserves unrelated approval feedback. Issue chats cannot claim a build, become a coordinator candidate, or receive coordinator fallback traffic.

Branch `feat/docket-tn7-chat-about`, final head `d52c6fe0c66f33ed189c05cc8872c4d50b8ccfb9`. Merged the requested integration tip `8231333585d7a0eda8b82ee639f8e8f96e7611d2` into the feature branch. Clean worktree. No push or PR.

- `5e7a231150998c59d528b3d88eb88201df0f888e` core, remote action and CLI regressions
- `716d22006c0b7326a819793217f259c488846c45` Inline window and offscreen tests
- `4a449946f4c56c5090b2c5bfe1dda27fde4c4dc8` keyboard order, wrap and repeatable fixtures

- `d52c6fe0c66f33ed189c05cc8872c4d50b8ccfb9` merge, far pull action row, far desk coverage and board fixture integration

## Evidence

Recaptured all seven before images from an archive of `82313335` with the render fixtures only and all seven after images from the merged code. Both sets matched the previous captures byte for byte. The focused run in `.pi/check/accepted823.log` passed 12/12, including `far_issue_chat_cards`, which renders the new far reader, Questions, Your steps and Pull requests with the same idle chat. Only fake services were used.

`builds/docket-tn7/evidence/manifest.json` has seven rows and 14 PNGs. Each final Request::Shot PNG matched its selected Inline blob at `a5606bdc176f27dfdabebfda5e32d9318a777e07` **byte for byte**. Fixed the question ID and relative pull age in the fixture. Compared the final rerender against both the manifest files and the pinned assets.

| Change | Comparison |
| --- | --- |
| reader-658 | Identical. Chat about this between Not decided and Move to Backlog. |
| reader-1198 | Identical. Open chat and green Live on the status line, approval actions below. |
| question-1198 | Identical. Chat about this beside Accept. |
| step-1198 | Identical. Open chat and teal Idle beside Cannot do. |
| pull-1198 | Identical. Chat about this before Send back. |
| starting-658 | Identical. Shared Starting chat… busy button above the existing approval error. |
| failed-658 | Identical. Retry chat in the original slot, red Herdr recovery message below. |

Red first: a working issue chat counted as building instead of stalled; local Chat about this was absent; the reviewed far action did not reject a stale version as changed. The fixed CLI tests cover check/stale claim, ready, stalled, global/repo capacity, simultaneous build plus chat, stale version and receipt replay. The isolated GPUI test checks offline no-op, old launcher, bad role, keyboard activation, retry, one launch and two focuses. The machine test refuses another press during launch. The far test checks the qualified `work_mac/t9` target and rejects a coordinator address, a nested machine address and stale review. No real chats, coordinators, test terminals or desktop windows started. No scratch addresses to retire. The only Docket window at final check used the normal runtime directory.

## Launcher contract for sk-s2a

`crates/docket-core/src/issue_chat.rs::open` runs `coordinator-start <absolute-repo> --issue <ticket> --headless --json` as separate arguments using the configured launcher. On success exit 0, stdout a JSON object `{"chat":{"address":"t7","role":"issue-chat","ticket":"<ticket>"}}`. Local terminal address only, 4096-byte output budget and 10-second command deadline. By return, `hc ls --json` and `hc get t7 --json` must show the live terminal, launch cwd equal to the repo root, labels `role=issue-chat`, `ticket=<ticket>`, nonempty `herdr.space=<repo space>`, no `scratch=1`. Status `idle` or `done` displays Idle. The launcher must ensure one chat per repo/ticket under lock, choose the right space, refuse unknown/closed tickets, and brief only that issue. Never start or steer builds or the owner chat. Unsupported flags should exit 2. No fallback. Docket itself runs `herdr-app do agent.focus --terminal t7` or `--terminal work_mac/t7`, not `--focus`. An observed existing chat skips launch.

The far peer must support the optional coordinator `issue_chats` map and the reviewed v1 `issue_chat` operation (project, store, coordinator version, target ticket, empty args, unique receipt ID). Only a matching confirmed receipt can focus. Older peers do not advertise this action. Pull ticket hints are resolved on the repo machine.

## Try it

From `docket-chatabout`, run `nice -n 19 env CHAT_SHOTS="$PWD/.pi/check/try" CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-window --lib --locked chat`. Expect seven passes, including the isolated fake launcher and seven rendered `*/after.png` files. No app registration, browser preview, database, seed, walkthrough or video applies to this native GPUI build.

## Review notes

Reviewed the original diff against `ae268615` and the integrated changes against `82313335` in this session. The merge needed a fix to pass 21m’s proposal transform through the shared board fixture. The new far pull row places Chat before Send back and disabled Approve, preserving the original layout on unlinked pulls. The other three far render paths retained their action calls.

- Standards: shared busy control and table-driven request transitions, no lint exceptions. Replaced the ignored capture test with the repo's opt-in environment convention. No outstanding important findings.
- Spec: fixed a wrapped Backlog menu extending outside the reader, restored keyboard paths to Approval, Move and pull approval, and aligned far pull chat with Send back. The screenshot fixture now scrolls to the final card instead of a fixed offset that left it offscreen after narrow wraps. No selected picture differences remain.
- Risk: verified with shipped code that repeated presses do not send a second request, repeated far receipts do not replay, and a chat cannot mask a stale claim or take a slot. Existing coordinator versions exclude issue chat turn changes. No new persistent session store. The existing remote receipt book records reviewed actions. Cross-window launch races depend on the launcher lock.
- Unverified: real sk-s2a briefing, lock and space placement, hardware focus and live far transport were outside the fake-only brief. The docket-21m render paths have now been tested on the merged branch. No outstanding product changes identified in this branch.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited **0**. Full output `.pi/check/merged-gate2.log`. Window 636 passed, 0 failed, 0 ignored. `git diff --check 82313335...HEAD` clean. Main checkout `docket check`: valid, no errors, three unrelated warnings.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (1071 tests, 0 expectations)
Ran 10 tests in 0.241s
OK
Ran 23 tests in 0.004s
OK
```

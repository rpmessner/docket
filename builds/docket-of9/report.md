# docket-of9 — single approval record

Ready for coordinated release, **not installed**. Worktree `/home/rpmessner/dev/utils/docket-approvalcutover`, branch `feat/docket-of9-approval-cutover`, head `8be34cb0afa83c75e137a6f2d544807bbb2b0a73`. Commits `af2c918` receipt and CLI, `c525cb4` window and clicks, `00d7fed` verification, `8be34cb` merge of integration `00fe07c`. Install the complete head, not an intermediate commit. No push, PR, live merge, real approval write, owner window, new terminal or service. The existing untracked `tickets/docket-of9.md` remains untouched. Main checkout ticket in progress. `docket check`: valid, no errors, 30 warnings.

## Result

The local window publishes one v1 receipt for the displayed URL and head, never a question. Tracked checkouts share Git common storage and the main write lock; watch uses the data directory only. A per-pull directory lock, validation of sibling records and atomic no-clobber publication precede notification. The receipt is synced outside the scanned directory before publication; a duplicate cannot notify. Both routes use the existing URL message, keeping their different coordinator resolution. An old question or watch approval no longer clears an open pull. Send back remains independent. The live `pull show URL --json` result is exactly `version,pull,head,approved,reason`; see `docs/specs/pull-approval.md` → Contract for the guards. No legacy JSON mode. Human-readable legacy watch history remains.

## Install order and rollback

**Preferred:** build and hold all three final heads, test the staged pair, and have the owner Approve each in the old window. Merge all three release PRs with the old readers and one fresh exact server pin per PR *before activation*. Keep the old tools active for these merges. If the repos are live symlinks, merging and updating the local checkout are different actions: delay local updates until all release PRs are merged. Pause all guarded merges, install docket CLI and window together, update dotfiles and skills together, reload sessions as applicable, verify both installed paths and the skills closeout check, then resume tracked merges only. Do not remove or disable the guards. Keep watch-only refused. No dual write needed.

The proposed alternative works only with those constraints:

1. Stage the three changes, including both protections. Safe.
2. Approve each final head under the old window. Safe; freeze the heads and check they are still open and unchanged before each merge.
3. Merge docket under the old guards. Installing the new binary now preserves **existing** head-bound questions. Pause docket merges. Old guards ignore new receipts; they can still accept an older valid question for that exact URL and head. Lack of a question blocks a new-style approval. The pause is operational, not a software interlock.
4. The two remaining release merges can use the old questions only if both old readers stay in place until both are merged. Do not activate the first guard or closeout change while the other still needs a question. A new guard rejects old docket JSON and, with new docket, rejects question-only data. If a head moves, stop. Prefer finishing the upgrade under pause and obtaining a fresh owner decision through the matching stack; if bootstrap requires the previous writer, restore a compatible prior CLI/window together under pause, verify it can read the question store (including any newer design records), get a fresh owner click at the changed head and repeat the release checks. Never migrate, fabricate or copy approvals or relax a guard.
5. After installing all components, rerun the comparison against their actual paths. Require exit 0, all three paths switched, zero discrepancies and skills closeout parity. Watch-only is a separate later enablement; the current suite expects refusal. On any failure keep merges paused, restore the last compatible versions together for diagnosis or fix forward, and reverify before resuming. A mixed install or rollback to question readers is not permission to resume.

## Verification

- `target/of9-staged.log`: `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 python3 -Bu .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles-receipt/agents/claude-hooks" "$HOME/dev/utils/skills-approvalrecord/pi/house-guard/index.ts" --previous "$HOME/.cargo/bin/docket"` exited **0**. Python, shell and Pi switched. Staged dotfiles `d786e14`; Pi files unchanged across skills `0148abe` to `c420821`. 12 CLI receipt cases, 0 mismatches; 441 question file sets (3 historical accepts, 202 invalid), 137 command checks, 0 discrepancies. Includes URL/head mismatch, missing, wrong role/source, unknown version, merged, empty gh failure, duplicate and missing pins, deferred merge, watch refusal. Simulated racing push after allow: server equality model rejects old pin and actual guards reject both retries. No GitHub call. All three rejected old CLI shape.
- `target/of9-old.log`: same command with `dotfiles` and `skills` (old `cfea40c`, `cdbc08b`) exited **3**, Python/shell/Pi **not switched**, not a pass. Docket 12 cases, 0 mismatches. 441 file sets, 136 command checks, 55 conservative denials, 0 legacy discrepancies. Both runs after integration compared the previous installed binary and built CLI in one scratch checkout: `question show ID --json` identical 519 bytes; `question ls --json` identical 521 bytes; final `action=accept`, `head=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa` in both. `--previous` is the repeatable check; preserve the old binary for it. Pi calls the shared shell hook. This does not independently run skills' dispatch closeout script; its coordinator owns that test.
- Rust oracle: 14 question tests, 10 CLI and 7 core receipt tests; `cutover::reader_matrix` feeds verify-merge. `python3 -B -m unittest discover -s .agents/skills/verify-merge`: 2 passed. A direct scratch inline probe was declined by the write guard (unclear destination); the approved file-tool form is implemented in the verifier using existing scratch fixtures.
- Red first: strict CLI shape failed all 10 prior responses; writer seam missing before implementation; pointer test showed the old Answered count increasing. Green: `concurrent_clicks_publish_once`, `approval_does_not_create_an_answered_card`, `old_open_pull_asks_again_and_reopening_legacy_question_does_not_repeat_alert`, `approval_moves`, `approved_then_failing`, `watched_approval` (checkout tree identical before and after both clicks), `pull_approval_requests_belong_on_the_pull_requests_tab`, `pull_branch_match_notifies_resting_coordinator_after_publication`.

## Design

Owner decision `docket-q-99f1a8141e5d3755` recorded in the spec: “Fine: approvals live on the pull request card only”. [Design comparison](design.html). Before/after pairs under `design/{before,after}/`: `watch-approved-658.png`, `watch-approved-1198.png`, `watch-answered-658.png`, `watch-answered-1198.png`. Offscreen fictional alpha #7, real pointer input. The old default Answered filter hides the merge answer but includes it in the count. No new card or reopen; the coordinator receives the URL. The deprecated coordinator configuration warning is from the fixture. Final merged renders in `target/of9-final/`: ImageMagick `compare -metric AE -extract WIDTHx555+0+165` against the before captures returned **0 differing pixels** in both approved card/receipt regions. No browser, unit, DB, preview, recording or scratch window.

## Try it

From the worktree, set `DOCKET_WATCH_SHOTS` to an empty absolute temporary directory and run `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test -p docket-window --locked approval_does_not_create`. Open `offscreen-fixture-watch-{approved,answered}-{658,1198}.png`. Expect the receipt on the pull and no new Answered entry. Do not test with a live approval store.

## Review

Reviewed against `900cbd39c9d8ece066b5acd9f1af6af3d9dde0f3`, isolating the 26-file feature delta against `00fe07c`. No open Critical or Important findings for docket's scope.

- Standards: retained the window decision/refresh machines and added a test-only deployment machine rather than a runtime fallback. Fixed Clippy findings, no lint exceptions or protected-file edits in the feature delta. No changes to question files; n63 changes came through integration. Catalog lines 152/155 only, skill.txt 78–88, README 143, 208–217, 256, 264–265, 604–605. Command syntax, root help fixture and parser entries unchanged.
- Spec: tracked routing, URL notices, answered history and watched storage checked. Fixed old fixture assumptions (including wrong-origin rows), kept question checks and word filter. No visible changes pending for the local card/notice beyond the approved decision. Far read-only `crates/docket-cli/src/remote.rs` still uses legacy history by agreement; file follow-up for R11 before enabling remote intent. Do not transfer receipts between machines.
- Risk: separated cached watch history from authorizing receipts, checked lock contention and refused redirected stores. Window assertion and trusted local installation/files, not signatures. No protection claimed against privileged filesystem races. A publication followed by a sync or notice failure may leave a durable record without delivery; retry cannot overwrite it. CLI is intentionally wire-incompatible. Old window writer API `Approval::publish` retired; legacy question APIs remain for compatibility, not a v1 write path.
- Authorization paths: local Approve alone calls the v1 writer. No CLI approval command. Only a validated open live URL/head can yield a positive verdict; malformed, ambiguous and unavailable results refuse. Questions, Answered, generic owner answers, legacy watch records, notices, Send back and remote display cannot grant v1. Old question-only guards remain unchanged until switched. For direct Python, Claude shell dispatch and Pi, require enabled policy and a single server pin. GitHub must enforce the final race check; no real merge tested. The deployment table describes a coordinator freeze, not a runtime switch.

### Consumers

Window reads stores directly, not old `pull show` JSON. `question/delivery.rs` prints the command, not its result. The old dotfiles `merge-approval.py` uses gh and `question ls`; the shell wrapper and Pi `index.ts` dispatch it. Old `skills/dispatch/scripts/closeout.py` uses gh and question history, `closeout.md` also instructs question verification, and `skills/dispatch/global.md` describes legacy watch keys. Staged dotfiles and skills closeout consume the flat verdict. Docket CLI tests `pull.rs` and `receipt.rs`, `catalog.rs`, `skill.txt`, README, both specs and verify-merge updated. No other active consumer of nested `verdict` or `approval_store` found. Historical build records not rewritten.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited **0**. Full output `target/of9-gate.log`. 604 Rust passes including repeated platform check, 0 failed/ignored. Two fixture diagnostics for missing evidence/recommendation, no compile warnings.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (608 tests, 0 expectations)
Ran 10 tests in 0.305s
OK
```

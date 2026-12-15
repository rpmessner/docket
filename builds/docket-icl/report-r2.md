# docket-icl — Picture list

Commit `c62e59ac8d8f4c917577122b610cefbdb81b37c2` on `feat/docket-icl-picture-reasons`, reviewed against `ce9aa6222badb3aa9e5f71476740ffed2fd13da1`. Clean worktree. No push, PR, installation, ticket close or scratch terminals.

The card and list retain all failed pictures. Each download has its own Retry, disabled while trying. Replacement and setup problems have no Retry. A successful retry removes only that failure; clearing the last restores the checklist. When Send back was already available, the existing record includes the reasons without number separators. No new notice or change to action eligibility.

## Try it

From `/home/rpmessner/dev/utils/docket-picreason`:

```sh
shots=$(mktemp -d)
DOCKET_WATCH_SHOTS="$shots" CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 cargo test -p docket-window --locked marked_pull
printf '%s\n' "$shots"/*.png
```

Open the size and retry shots. For #158, warning-colours Before shows 9,392,320 pixels against 9,000,000 with no Retry. Badge After shows Download failed with Retry. The tests click the control, draw the disabled retrying frame, then check the ready checklist. Six marked-pull tests passed. Native GPUI offscreen test, no browser, preview service, database, seed, walkthrough or recording.

## Evidence

Under `/home/rpmessner/dev/utils/docket/builds/docket-icl/`:

- size658: `evidence/size658/before.png` → `evidence/size658/after.png`
- size1198: `evidence/size1198/before.png` → `evidence/size1198/after.png`
- retry658: `evidence/retry658/before.png` → `evidence/retry658/after.png`
- retry1198: `evidence/retry1198/before.png` → `evidence/retry1198/after.png`

Same fake gh and PR at each width on base and head. The base regression recorded Retry on all four cases instead of only downloads. ImageMagick verified eight distinct pixel signatures, all unlike the four approved sheets. 1316×1800 and 2396×1800, at most 4,312,800 pixels.

Differences from the mockups: full 2× window at 900 logical pixels high rather than isolated card sheets. One real rendered fixture per shot, not stacked versions: demo/alpha #158, test-1.1, warning-colours and badge, different title, branch, age and metadata. The existing navigation, screenshot control, ticket link, approval explanation and coordinator footer remain. At 1198 the board shares the window, so the second column wraps, the picture side can wrap and the existing PR title clips. At 658 the reason sits below the name. Native theme, typography, line heights, margins and button sizes follow GPUI. Mixed, retrying and recovered states are tested rather than composited into the screenshots.

## Standards

Reviewed the eight-file diff locally. The exhaustive picture machine returns Fetch as data; the executor performs the I/O. Fixed lint findings before committing. No suppressions, guard, dependency or protected file changes. No outstanding findings.

## Spec

Checked both widths and expanded cards, repeated failure, mixed replacement/download, successful retry, setup and size classification, and the existing send-back record. Fixed the original first-error return, indiscriminate Retry and list-wide refresh. Setup/stale listing recovery uses the existing Refresh. No Critical or Important findings open. The pre-existing title clipping is outside the picture row; no unrelated layout change.

## Risk

The listing review identity and attempt identity must both match. Gate results: `late_success_cannot_enable_a_new_listing_or_replace_a_failure ... ok`, `only_retry_fetches_and_only_the_current_attempt_can_finish ... ok`, `marked_pull::recheck ... ok`, `marked_pull::mixed_pictures ... ok`. No public schema or wire change. Validation still checks the viewer set and limits, including on approval. Collecting every result can take longer than stopping at the first timeout. No open Critical or Important findings.

## Verification

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited 0. Full output: `/home/rpmessner/dev/utils/docket-picreason/.pi/gate.log`. The CLI suite printed missing-evidence and missing-recommendation warnings; no compiler warnings. Main checkout `docket check`: valid true, errors [], eight warnings. `git diff --check` clean.

```text
test result: ok. 421 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (751 tests, 0 expectations)
Ran 10 tests in 0.236s
OK
```

## Not verified

No real GitHub traffic, live desktop, owner window, or actual coordinator delivery. No separate combined-project screenshot. Publication and ticket close remain with the coordinator.

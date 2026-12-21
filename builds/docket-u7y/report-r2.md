# docket-u7y · Grid

Branch `feat/docket-u7y-design-grid` in `~/dev/utils/docket-designgrid`, clean at `85adacef6600e1770978aac5aa3d1e3a92fd930c`. Product, model, CLI and compatibility tests: `fa0d58b4de975002c8585879d24c4222b2f07919`. Offscreen fixtures and interaction tests: `85adacef6600e1770978aac5aa3d1e3a92fd930c`. No publication, ticket closure, scratch terminals or desktop windows.

Named proposals show one row per change. View opens an After. Single has a shared Before thumbnail; Paired keeps the same Before while switching options. Missing Before gets an explicit box, After only notice and disabled Paired control. The next comparable change restores the preferred mode. Pictured picks require every proposal image to load, even if the failed picture is in another column. Neither is not a pictured pick.

## For skills

Upgrade all readers before filing named sides. No new flag. Change `question new --kind design --design-options` from per-change URL arrays to this JSON (replace OLD, BLUE and RED with distinct immutable same-origin URLs):

```json
{"Blue":{"badge":{"before":"OLD","after":"BLUE"}},"Red":{"badge":{"after":"RED"}},"Neither":{}}
```

Use `--option Blue --option Red --option Neither --evidence OLD --evidence BLUE --evidence RED`. Name badge in the ask. In option and change order, file the optional before once per change, then that option’s required after. Do not copy the Before. For a new screen omit before throughout. Keep fixture, state, width and capture path identical on both sides; label mockups. The 16-picture cap and one-origin rule remain. Old arrays still work and display in the legacy viewer; don't mix forms. Update `to-tickets` (currently instructs copying Befores) and consumers expecting arrays. Existing answered records are not rewritten.

## Try it

From the build checkout, use a fresh directory each run:

```sh
shots=$(mktemp -d)
DOCKET_DESIGN_SHOTS="$shots" CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 cargo test --locked -p docket-window --lib input_tests::design::grid
printf '%s\n' "$shots"
```

This seeds temporary Git repositories, serves synthetic station charts locally and drives the actual GPUI controls offscreen. Compare `offscreen-fixture-1198-4-default.png` with `1198-4-maximum` and `658-4-default` under the same prefix. Expect three Afters beside Before, a range and arrows for option four, and Pick under each visible option. The test clicks through to the final column and checks the recorded pick. Compare `single`, `paired` and `missing` at both widths. No preview service, owner URL, database, browser walkthrough JSON or video applies to this native offscreen build. PNG captures are the recording.

## Evidence

Relative to this report. Before and After use the same renderer, chart fixture, long ask and widths; Before exercises the retained legacy array layout with copied Befores, not an independent checkout of the base binary. After uses named sides. Wind and Waves have shared Befores, Visibility has none. Single and Paired show Bars for Wind, Missing shows Bars for Visibility.

| Change | Before | After |
|---|---|---|
| card-658 | [legacy](evidence/card-658/before.png) | [Grid](evidence/card-658/after.png) |
| card-1198 | [legacy](evidence/card-1198/before.png) | [Grid](evidence/card-1198/after.png) |
| single-658 | [legacy](evidence/single-658/before.png) | [Grid](evidence/single-658/after.png) |
| single-1198 | [legacy](evidence/single-1198/before.png) | [Grid](evidence/single-1198/after.png) |
| paired-658 | [legacy](evidence/paired-658/before.png) | [Grid](evidence/paired-658/after.png) |
| paired-1198 | [legacy](evidence/paired-1198/before.png) | [Grid](evidence/paired-1198/after.png) |
| missing-658 | [legacy](evidence/missing-658/before.png) | [Grid](evidence/missing-658/after.png) |
| missing-1198 | [legacy](evidence/missing-1198/before.png) | [Grid](evidence/missing-1198/after.png) |

Six extra captures in the worktree `.pi/preview3/` sent to t1fx. Coordinator accepted the revised layout. At 1198 the actual shell splits, unlike the full-width mockup. Card and Single stay in Decisions, Paired spans both panes. Shared Before stays fixed. Below 616px of pane width, change labels move above each row and pictures have an 82px minimum allocation. Arrows move one column at a time when the range exceeds capacity. At 658 and both tested 1198 splits three Afters fit. With four the fourth is reachable via the right arrow. Wider panes can show more.

## Review and limits

- Standards: fixed the stale per-option loading guard and verified prior hashes including a historical copied pair. No protected changes. Fixed lint findings without exceptions. No open blocking findings.
- Spec / composition: major issue fixed: the default split initially showed only one After and clipped the title. Wrapped title, grouped metadata and moved change names above the pictures. Minor issue fixed: the No Before box now fills the cell. Reviewed both widths for balance, spacing, row rhythm and grouping. Single's fourth thumbnail wraps in the split. Small pictures communicate shape; open them for detail. No remaining blocker identified.
- Not verified: live owner store, network fetches, interactive desktop, other themes or external skills rollout. Used the eight Grid images at the pinned design report commit `ed4a82ded081e8de5cebc7e055f1e3b8b96c1b44` rather than running the prohibited real-store question command. Like-for-like content is a filing responsibility; URL and side validation cannot prove pixel semantics. Coordinator owns owner review and publication.

## Verification

Focused: 15 core design tests, 14 CLI design tests and 14 window design tests passed. Main checkout `docket check`: valid, no errors, unrelated claimed-but-idle warnings. Commit hook also reported unrelated docket-akf and docket-e7x records. `git diff --check HEAD~2 HEAD` clean. Gate log `.pi/gate.log` in build checkout. `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited 0. The CLI fixture printed missing evidence/recommendation diagnostics for a text question; no compiler warnings.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (681 tests, 0 expectations)
Ran 10 tests in 0.283s
OK
```

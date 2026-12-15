# docket-u7y · Grid after integration

Final head `bc089296c783663eee9bda90e27feebdc42a206b` on `feat/docket-u7y-design-grid`, clean. Integration `8af14f331e5d0d996fafffc884954f047e343ef6` is an ancestor. No ticket diff against integration. No push, PR, scratch terminals or desktop windows.

`e8d0d00e557b25ccfd0ce9cebc78361627fd89b7` resolves the merge with `86aaae8` and includes the committed blocker file from `8af14f3` as authorized. The second merge recorded ancestry only: both commits have tree `eea6694b9d7b6bb8c46dab3601ac316a874f05b9`. The commit hook passed without bypass.

## Review

- Standards: retained parallel image loading, visible-picture priority, clicked state and decoded-image reuse. Grid retry now passes the clicked URL to the loader. The concurrent test settles the failure first and checks both picks remain unavailable until retry succeeds. `git diff --check 8af14f3 HEAD` passed. Main checkout `docket check` valid. No open integration findings.
- Spec: retained shared Before, column position, and the approved real-pane layout. All 18 focused window design tests passed, including design dispatch, cache reuse and Grid navigation. No changes to the filing contract or remaining implementation work. [Report r2](report-r2.md) has the full For skills section, review and limits. Live owner records, desktop and network were not exercised.

## Evidence

Rerendered all eight pairs after conflict resolution and verified all 16 files against the new captures. Both sides of card-658 and card-1198 differ only in the generated question ID, with differences confined to 19-pixel-high text bounds. All 12 viewer captures are pixel-identical to r2. The subsequent ticket-only recovery changed no rendering code.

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

## Try it

From the build checkout, run `DOCKET_DESIGN_SHOTS=$(mktemp -d) CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 cargo test --locked -p docket-window --lib input_tests::design::grid`. The native offscreen tests seed temporary repositories and exercise the fourth option, shared Before, Paired and After only. No browser, preview service, database or video. Reviewed PNGs are in `evidence/` above.

## Final gate

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited 0 at `bc08929`. Log: `/home/rpmessner/dev/utils/docket-designgrid/.pi/final-gate.log`. The text-question fixture printed its missing evidence and recommendation diagnostics.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (717 tests, 0 expectations)
Ran 10 tests in 0.279s
OK
```

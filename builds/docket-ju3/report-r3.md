# docket-ju3 · Notice after integration

Head `940e799fbcd59e7f5e7849f31f2b43ec7555e471` on `feat/docket-ju3-backlog-refusals`, clean. **Zero pixels changed in any of the four after captures.** The final gate exited 0.

- `5b601724f1abdd0d9aeb8162e770f2769b841b1a` merged split desk through #196, including #186, #188 and #195.
- `940e799fbcd59e7f5e7849f31f2b43ec7555e471` merged #197 after it landed during verification. Current `origin/feat/docket-dnc.37.3-split-desk` at `86b7fa1461e1aaced386c443807f9809827cf7df` is an ancestor.

## Evidence

`before.png` is the original product at `56ab4fdec0c7372bafa587dc414efdf20842f206`, rendered offscreen with the same test fixture and clicks. Only the test module and its expectations were adapted for the old code. `after.png` is the integrated Notice. The change name describes the interaction state, not the version. Each pair uses the same logical width, eight parked tickets across two projects, and the same success receipt. All eight files have distinct SHA-256 hashes and distinct decoded pixels.

| Change | Base | Notice | Pixels changed vs reviewed Notice |
| --- | --- | --- | ---: |
| before-658 | [before](evidence/before-658/before.png) | [after](evidence/before-658/after.png) | 0 |
| before-1198 | [before](evidence/before-1198/before.png) | [after](evidence/before-1198/after.png) | 0 |
| refused-658 | [before](evidence/refused-658/before.png) | [after](evidence/refused-658/after.png) | 0 |
| refused-1198 | [before](evidence/refused-1198/before.png) | [after](evidence/refused-1198/after.png) | 0 |

ImageMagick `compare -metric AE` returned 0 for each full window and each logical crop against reviewed head `333fb80367311bd47f41e1ee370d01e199e776ed`, and for each final-head crop against the delivered after file. The previous `notice.png` and `window.png` files are archived under `.pi/r3/reviewed/` in the worktree; the evidence folders now contain only the pairs above.

## Try it

Compare the refused-658 pair: the base puts the heading diagnostic and Dismiss above the first alpha row. Notice explains the refusal and delivery on the second row. At 658 the test clicks Use epic approval; at 1198 it clicks Approve. Repeated clicks leave the ticket parked and send no duplicate.

```sh
cd /home/rpmessner/dev/utils/docket-backlogrefusals
shots=$(mktemp -d)
DOCKET_WATCH_SHOTS="$shots" CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 cargo test --locked -p docket-window --lib backlog
ls "$shots"
```

Native headless GPUI, seeded scratch Git repositories and recording hc stub. No preview unit, owner, URL, database, browser walkthrough or video applies. No desktop windows or scratch terminals started. No live owner actions, real delivery, installation, push or PR.

## For skills

`docket show ID --json` includes `proposal_complete` (boolean), independent of owner approval. No new command. See [round 2](report-r2.md) for implementation and window-local deduplication limits; the evidence paths above supersede that report.

## Review and verification

- Standards: both merges were conflict-free. Reviewed the automatic merges in the command catalog, wake tests and spec. `git diff --check` passed. Stable patch ID `38c899d72033fb2d27af19b05b96f69dbbe0a3e4` matches the reviewed feature diff against the original base. No ticket, question or build-record diff against integration.
- Spec: 10 focused Backlog tests and 18 focused design tests passed. The final gate also ran Grid, design pickup, design wake, and Backlog tests. The original-base fixture reproduced the unstyled refusal. Visual review confirmed no change to the selected Notice.
- Risk: no changes to the reviewed feature’s write, delivery or JSON behavior in either merge. No open Critical or Important findings or remaining implementation work. Main-checkout `docket check` valid, zero errors, unrelated claimed/nothing-running warnings.

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited 0 after each merge. Final log: `/home/rpmessner/dev/utils/docket-backlogrefusals/.pi/r3/gate-197.log`.

```text
test result: ok. 401 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 44.01s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (724 tests, 0 expectations)
Ran 10 tests in 0.266s
OK
```

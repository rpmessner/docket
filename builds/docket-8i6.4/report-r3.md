# docket-8i6.4: Follows on the publish base

Merged `origin/feat/docket-dnc.37.3-split-desk` into `feat/docket-8i6.4-initiative-line` without conflicts. The remote-tracking ref still pointed to `ae268615` after capture. The worktree is clean. Nothing pushed.

## Evidence

Captured: ae26861516cef16de0510fc1a3493e22f52cee38 8cf64b3d344f38ca9cdcfcf39c241a619ffa49e6

Recaptured all 11 before/after pairs through `Request::Shot` on the merged head, with initiative links cleared for the before fixture. Refreshed `evidence/manifest.json` and added `starting-658.png` as the extra view for `coverage-658`. All 23 files match the new renders byte-for-byte. None changed from r2.

ImageMagick AE against `e73aaa52aa45103e7f290d844ad26d61ef0878d0`: **0 differing pixels** for each before vs today and each after vs Follows: line-658 (Focus), line-1198 (Resume), coverage-658 (Start), coverage-1198 (conflict). The opposite widths, compact 480, lane headings and no-repo view also match r2.

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited **0**. Window: 625 passed, 0 failed. Text guard: 1052 tests, 0 expectations. Python: 10 and 23 passed. Fresh capture run: 2 passed, 0 failed. Logs and renders: `.pi/recapture-8cf64b3d/`. `git diff --check ae268615...HEAD` clean. Main checkout `docket check` valid, unrelated warnings only.

## Review notes

- Standards: no manual merge edits. The auto-merged Board and window changes add scroll handling without changing the scoped controls.
- Spec: the approved pictures still match exactly. See `report-r2.md` for the selection, coverage and UX review.
- Risk: `213f1b52` aligns the scoped command and fake with the merged skills launcher. The repo-first interactive Start/Resume and pinned Focus regression test, stale-target test and repo-pair tests passed on this merge. No real coordinator ran. The owner's live trial remains outstanding.

## Try it

From the build worktree, run `out=$(mktemp -d); nice -n 19 env INITLINE_OUT="$out" CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test --locked -p docket-window --lib initline` and inspect `$out`. Select an epic on Board in the installed build to check its name and action, then return to Epic map for repo controls. Native offscreen tests only: no preview service, database, browser walkthrough, video, scratch terminal or desktop window.

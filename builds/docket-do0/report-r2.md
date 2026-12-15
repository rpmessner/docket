# docket-do0 — round 2

Restored refusal for new legacy paths in 60d89ddbdc41a83bb5b6156514e9fa42cdd8dce1, following c55b6146da12b958d7ba7b2e07e162b64b93edf5 and ticket 50c21b6d9edab1e2aecf373d3af1693bf43f60e0. Clean worktree, no push or PR.

Both checks count existing legacy documents, including edits. Both reject staged additions, non-ignored untracked files, and rename destinations within or into legacy folders. Each error retains the doc path hint. Standard layout and allow exemptions still apply first. Spec §14 has the table; help and embedded skill reflect the exception to staged-only checks.

Scratch reproduction: round 1 accepted `git mv archive/old.md archive/renamed.md` in both modes (plain warned). Now both exit 2 with one error for `archive/renamed.md`: “archive is a legacy folder: existing files can be edited, new files are refused”, `docket doc path note <kind> renamed`. Moving back to the HEAD path yields `{"valid":true,"errors":[],"legacy_skipped":1}` in both modes.

Cost: with legacy configured, one tagged `git ls-files` plus one cached additions-only `git diff --no-renames` per check, not per file. Plain adds the listing; --all adds the diff. Without legacy, each keeps its single Git command. The listing walks the working tree; plain filters to legacy documents before checking indexed paths on disk. Median subprocess times over 15 runs in this checkout: listing 501 paths (17,107 bytes) 7.04 ms; cached diff with no staged additions 6.27 ms. These are Git timings, not total check latency.

Review against 5aa1ac3: Standards — no lint changes. Spec — CLI tests cover each row in both modes, unrelated layout failures and an unborn branch with staged legacy HTML. Risk — plain checks now scan for untracked files when legacy is configured and can block unrelated commits until misplaced documents move, as requested. No blocking findings.

Regression test failed before on missing plain legacy count. All 17 CLI document tests then passed. `docket check` valid (existing stale docket-b1n warning). `scripts/gate.sh` exited 0:

```
text guard ok (383 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.271s

OK
```

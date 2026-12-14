# docket-do0 — legacy document checks

Before: in a scratch Git repo with `[docs] legacy = ["archive"]`, `check --all` exited 2 with `valid:false`, one error per file, not a folder warning. For `archive/old.md` both untracked and committed: “archive is a legacy folder: existing files can be edited, new files are refused”, command `docket doc path note <kind> old`. Plain check ignored the untracked file. Both modes used the same unconditional error for legacy matches. Spec §14 covered new files, not rejection of existing ones.

After: same committed repo, `check --all` exited 0: `{"valid":true,"errors":[],"legacy_skipped":1}`. PTY: `Legacy documents skipped: 1` then `tickets valid`. Layout and allow matches take precedence. Only otherwise misplaced legacy files count. Plain check warns once for staged additions and points to `docket doc path`; `--all` reports the count only because its combined file list doesn't distinguish new files. No extra Git scan. Zero count omitted.

CLI regression failed before (exit 2 instead of 0), passed after. Covers edited tracked Markdown, staged HTML, and `older/outside.md` still failing beside `old/`. All 17 document tests passed. `docket check` valid with existing stale go warning for docket-b1n. `scripts/gate.sh` exited 0:

```
text guard ok (383 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.513s

OK
```

Review against 5aa1ac3c8ddcdd617575dfb928bc3506a788f770: Standards — no findings, no protected changes. Spec — ticket criteria met; init/onboarding excluded per brief. Risk — staged legacy additions no longer block commits by design; consumers see an additional JSON field only for nonzero skips. No blocking findings.

- 50c21b6d9edab1e2aecf373d3af1693bf43f60e0 ticket
- c55b6146da12b958d7ba7b2e07e162b64b93edf5 fix, tests and spec

Worktree clean. No push or PR.

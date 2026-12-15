# docket-iwj integration round 2

Resolved all seven conflicts and committed `5e9bca817e0e03a2f046abb9a8a152317a3c5b64` on `feat/docket-iwj-watch-pull-requests` (parents `908a163`, `98a53a8`). Hooks passed, worktree clean. No push or PR.

- Watched repos use a separate pull contact, not a Go connection. The footer shows `Coordinator: lead` for the resolved fixture and disappears without a name. No Start, Use this one, Go, Questions or Answered. Normal repos retain the new controls and Answered tab.
- Recheck the live destination after approval and for merged/closed notices. A test changes coordinators between listing and closure and verifies only the new coordinator receives the notice. Ordinary resolution still returns NotConfigured for watch-only repos.
- The watch sentence uses the shared selectable Pulls element. A rendered drag and copy test verifies it. The incoming restriction on `question new --pull` remains in place; watched approval never creates a question.

## Verification

The initial rendered regression test caught the extra Answered tab. After the fix, tests cover absent, ambiguous and named coordinator states, with a configured launcher in the absent and ambiguous cases. The existing approval, restart, unchanged tree and split restoration tests pass. `scripts/gate.sh` exited 0 (213 window tests); `git diff --cached --check` clean before commit. `docket check` valid, existing stale Go mark warning on docket-b1n only.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
[...]
text guard ok (352 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.259s

OK
```

## Captures

Replaced all four originals with fresh 1× headless GPUI renders. Verified dimensions on the delivered PNGs and reviewed the layouts. No live owner actions or desktop windows; checked Hyprland and runtime paths, none mine.

| Size | Watched, one waiting and one approved | Two normal and two watched |
|---|---|---|
| 658 × 720 | [Selected](evidence/watch-selected-658.png) | [Strip](evidence/watch-strip-658.png) |
| 1198 × 720 | [Selected](evidence/watch-selected-1198.png) | [Strip](evidence/watch-strip-1198.png) |

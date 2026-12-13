# docket-dnc.30.4 — Round 2

Merged `origin/main` (`fb7e11aed9ea7e75f12fd68072184e04c9873d82`) into `feat/docket-dnc.30.4-build-limit` at `96db01a289c3e81f8749045f0500ec702b8cf648`, first parent `5468349d06b0823f088d4d5ff475f3750d689826`. Hooks passed. Clean worktree; no push.

Resolved the only conflict in `crates/docket-window/src/model.rs`. The loader keeps the config path and build limits alongside notifications, the fallback coordinator and expanded per-repo coordinator paths.

Extended `crates/docket-cli/tests/commands.py` to run the build-limit writer on one scratch config with repos, coordinator, notifications disabled and a `[coordinators]` override. The parsed file matched all original fields plus `[builds] global = 4` and `[builds.repos] test = 1`. Changing and clearing both limits preserved the unrelated settings and comment. The focused CLI test passed independently; the gate also passed the coordinator fallback and build-control click tests.

`scripts/gate.sh` exit 0; `docket check` valid; `git diff --cached --check` clean before commit. No new scratch windows. Hyprland showed only PID 3076063 with the normal runtime directory; none using our scratch runtime.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (187 tests, 0 expectations)
Ran 9 tests in 0.232s
OK
```

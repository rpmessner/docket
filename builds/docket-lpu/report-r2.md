# docket-lpu — round 2

Merge commit `4c0ffc41d96aba6482ebb8090b65acfd02db4cfd` (parents `7b4ca20` and `16f5d3d`). Resolved README, CLI pickup, hold store and spec conflicts. Clean branch, hooks passed, no push or PR.

`Steps::publish` now maps Done and Cannot do on a hold-backed step to `OwnerResolved`. The retention table removes immediately, like Release, after saving the outcome under the shared writer lock. Asker withdrawal uses Release. Ordinary steps cannot release a hold. Observed closure and Go revocation still require matching full reads. README and decision 33a document the distinction.

`document_root` redirects linked readers to main. The merged store now retains the invoking checkout separately and refuses hold-step changes from linked worktrees before publishing history or removing anything. The CLI regression failed for both outcomes before the guard (linked commands exited 0). Both now refuse, preserve the open step and hold, then succeed from main. The test checks the hold file is gone before any refresh and reads back the saved outcome.

Checks: three focused Python CLI tests, three Rust CLI step tests, full gate, `git diff --cached --check`, `docket check` (existing stale Go warning docket-b1n). No scratch window opened; PID 2586433 uses the regular runtime directory. No wake changes relative to the incoming branch.

`scripts/gate.sh` exited 0. Tail (abridged):

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (369 tests, 0 expectations)
Ran 10 tests in 0.311s
OK
```

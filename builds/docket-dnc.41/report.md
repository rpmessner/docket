# docket-dnc.41 — ready for coordinator review

Base `d7460b4c3ec21e4ef2b7882fca534c89f5ad0e38`; commit `43cdd788cba12db41ec70a2691293e6ef9d053e3` on `fix/docket-dnc.41-go-unknown-worktree`. Hook passed. Clean worktree. No push or install.

The common Git directory shares Go marks, but ticket files belong to each branch. `check` treated every unmatched mark as corruption. The new CLI regression reproduced exit 2, `unknown go ticket in this checkout`, before the fix.

`check` now compares Git’s per-checkout and common directories via existing helpers. Main warns once per missing ID; linked worktrees stay silent. Under the store lock, owner cleanup refuses before deleting anything if a linked checkout has unknown marks, directing the owner to main. Main cleans both kinds. Closed-only cleanup still works. Malformed marks still fail before ticket lookup. Updated README, decision 33 and CLI help.

Verification: all 25 CLI contracts passed, including a scratch linked commit with a real pre-commit check, silent ready queue, capacity filtering, refusal without mark loss, main warning and cleanup, and malformed marks. `docket check`, `git diff --check` and `scripts/gate.sh` passed.

Standards review against base: no findings. Git helpers scrub inherited Git variables; no protected or window files changed. Ready.

Spec review against base: no findings. Shared repository loading already excludes unmatched marks from ticket data for all readers. No not-now store exists. No live window check per brief. Ready.

Gate tail (exit 0):

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (243 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.295s

OK
```

# docket-pbu — Split desk integration

Merged `feat/docket-dnc.37.3-split-desk` at `16f5d3d` into `fix/docket-pbu-quiet-notices` at `b16a264`. Merge commit `bb7275fea0c3373e17ee4e96d520f8f6189a1bb9`. Hooks passed; worktree clean. No push or PR.

Resolved conflicts in `pulls.rs`, `wake.rs`, `lib.rs`, `input_tests/wake.rs` and `docs/specs/docket.md`. Kept watched routing, step read guards, shared receipt retries and coordinator catch-up. Connection updates are partial observations, not settling refreshes.

**Step outcomes deliver immediately.** Like an answer, a saved outcome is a fact, not a readiness prediction. It uses the delivery receipt directly. `steps::outcome_precedes_settled_ready_notice` records no wake while a linked step blocks approved work; Done sends the outcome before any refresh. The first refresh sees the released ticket, the next sends ready once, and a repeat stays silent.

**Watched merge routing.** A recording-hc regression reproduced a new race: t99 received approval, but live route resolution redirected the merge update to replacement t42. `watched_merge_stays_with_the_approval_recipient` now passes: the live pull destination must match the approval recipient. Closed-without-merge still follows the current route. The same-refresh approved merge test also passed.

`docket check` valid (existing stale closed docket-b1n Go warning untouched). `git diff --cached --check` clean before commit. Headless tests only; no scratch window opened. `scripts/gate.sh` exit 0, 228 window tests passed including 52 recording-hc tests. Gate tail:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
test tests::platform_names_stay_in_platform ... ok
text guard ok (373 tests, 0 expectations)
Ran 10 tests in 0.304s
OK
```

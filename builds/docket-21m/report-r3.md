# docket-21m — publish-base verification

Captured: ae26861516cef16de0510fc1a3493e22f52cee38 c42c14d6d78b75fc00e380eaa7f49b9bdd307df9

## Summary

Merged `origin/feat/docket-dnc.37.3-split-desk` into `feat/docket-21m-far-layout` without conflicts. No manual resolution or follow-up code changes. Clean worktree, no push. The connected machine now shares Local’s responsive panes, decision strip, epic overview and footer. Focus shows the project name and still targets the remote coordinator. Freshness and Refresh share the machine notice row.

## Evidence

`evidence/manifest.json` now references `before-r3/` and `after-r3/`. Recaptured 22 base images from an archive of ae268615 with test-only fixture and capture code, and 44 far/Local images on merged HEAD. Verified all 66 files against their sources and checked dimensions (658×1200 and 1198×1200). All 44 head images are byte-identical to the reviewed round. Only the two before Work approvals images changed from the previous baseline.

## Review notes

Spec: both widths retain the reviewed hierarchy, Board counts and footer alignment, with one extra 32 px scope row on far. The base captures show the previous single-pane layout. Standards: integration required no changes to shared layout or remote action boundaries. Headless GPUI fixtures only; no live SSH, GitHub, hardware or second-machine checks. No new scratch terminals or windows.

## Remaining differences from Local

Machine selection, scope, freshness, receipts, errors and retry identify the destination. Sessions keep independent navigation and filters. Work and steps require a project; a project without ticket data has no ticket pane. Inbox, Answered and pull approval remain disabled with reasons; send-back depends on capability. Snapshot data drives counts, badges, approval groups, empty states and available actions. The fixture includes a far-only pull and receipt.

Graph uses dependency columns instead of the interactive canvas; no checkout menus, batch actions or local file operations. List uses compact snapshot rows and effective idle days. Snapshot search remains available. The reader uses remote links, plain text and Back to list. Timeline falls back to snapshot data for older or combined reads. No new remote operations.

## Verification

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on the merged head (`.pi/r3-gate.log`): 624 window tests passed, 0 failed; text guard 1051 tests, 0 expectations; Python suites 10 and 23 OK. Both capture runs passed. `git diff --check ae268615 HEAD` clean. Main-checkout `docket check` valid, no errors.

## Try it

From the build worktree:

```sh
shots=$(mktemp -d)
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 DOCKET_LAYOUT_SHOTS="$shots" cargo test --locked -p docket-window --lib studio_layout
```

Compare `far-board-1198.png` with `local-board-1198.png`, then the 658 pair. Expect the same six epic rows and Coordinator: docket footer, with the machine notice above the far desk. Native GPUI; no web preview, walkthrough or database.

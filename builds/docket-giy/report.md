# Report: docket-giy

## Cause
`kit::choice` in `crates/docket-window/src/kit.rs` previously passed its `label` directly as the GPUI `ElementId` to `kit::control`. On the Inbox tab, `mail_filters` in `crates/docket-window/src/view/messages.rs` rendered the `Inbox` folder button with `.id("Inbox")`, colliding with the outer `Inbox` tab in `crates/docket-window/src/view/panes.rs` (`.id(label)`). Because neither had a distinct ancestor element id, both shared the same GPUI `GlobalElementId`, preventing clicks on the `Inbox` folder button from firing its click handler after switching to `Saved` or `Dismissed`.

## What changed
- `crates/docket-window/src/kit.rs`: updated `kit::choice` to take an explicit `id: impl Into<ElementId>` parameter (matching `kit::primary`, `kit::secondary`, `kit::named_link`, `kit::preview`, `kit::checkbox`, `kit::rail_tab`, and `kit::icon_button`) instead of reusing `label` as the element id.
- `crates/docket-window/src/view/messages.rs`: passed distinct element ids (`"mail-folder-inbox"`, `"mail-folder-saved"`, `"mail-folder-dismissed"`) to `kit::choice` in `mail_filters`.
- `crates/docket-window/src/list/view.rs`: passed distinct element ids (`"list-sort-priority"`, `"list-sort-age"`, `"list-sort-changed"`) to `kit::choice`.
- `crates/docket-window/src/viewer/compare.rs`: passed `"compare-mode-paired"` to `kit::choice`.
- `crates/docket-window/src/input_tests/kit.rs`: updated the `kit::choice` call in `sheet` to pass `"sort"`.
- `crates/docket-window/src/input_tests/messages.rs`: added regression test `inbox_folder_reselect`, covering both `NarrowDecisions` (658px) and `SplitDecisions` (1198px), verifying real GPUI clicks on `Saved` -> `Inbox` and `Dismissed` -> `Inbox` return to `Folder::Inbox` and restore the inbox message list.

No visual changes. No scratch terminals were started.

## Evidence
1. Reproduced before the fix:
   - `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked input_tests::messages::inbox_folder_reselect`
   - Failed as expected: `clicking Inbox folder after Saved should return to Folder::Inbox`.
2. Verified after the fix:
   - `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked -- input_tests::messages input_tests::kit`
   - Result: `18 passed; 0 failed`.
3. Recorded full gate at passing HEAD `cdc244fa9bc0ac97223fb9db5e7f10e059bc2917`:
   - Command: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-giy --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh')`
   - Output:
     ```
     check_gate docket-giy: ok
     gates fix/docket-giy-inbox-folder: ok
     ```

## Review findings (against `7c5c9450d97f17372f8ccf8cbabefc59e30115af`)
- **Standards**: No findings (0 Critical, 0 Important, 0 Minor). `kit::choice` now matches the `id: impl Into<ElementId>` convention used by the other `kit` button constructors; no `#[allow]`/`#[expect]` added; formatting verified.
- **Spec (`docket-giy`)**: No findings (0 Critical, 0 Important, 0 Minor). Clicking `Saved` then `Inbox`, and `Dismissed` then `Inbox`, restores `Folder::Inbox` (setting `State::On` on the Inbox choice button) and brings the inbox message list back, with zero visual changes.
- **Risk**: Not triggered (no persistence, wire formats, public APIs, shared config, or concurrency touched; `kit::choice` is `pub(crate)` in `docket-window` and all 4 callers were updated).

## Commits
- `cdc244fa9bc0ac97223fb9db5e7f10e059bc2917` — `fix(docket-giy): give kit::choice explicit element ids to avoid Inbox tab collision`

## Remaining work
None.

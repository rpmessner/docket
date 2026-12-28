# docket-n0r.10: Merge main with custom project steps

Captured: 4ee327ac638bc29f68adbd0415397e5e2b64c796 90d1325394ec1dfc4ac2d555c193f53c1d17b19b

Merged `origin/main` through #658 into the branch for PR #648. The merge includes #651, #654, and #650. The base is the merge's second parent. The worktree is clean. Nothing was pushed.

## Conflict resolution

- `crates/docket-cli/src/rules.rs` and `crates/docket-core/src/pull/receipt/store.rs`: `repo rules` and the skipped-review recheck now share one rule read. Projects still on types use the factory policy. Moved projects use their active settings and the stricter build copy, then apply ticket exceptions. Unreadable followed rules do not fall back to the factory policy.
- `crates/docket-cli/tests/receipt.rs`: kept the move and skipped-review cases. Both use the same `repo rules --pull` test helper.
- `crates/docket-window/src/view/picker/settings.rs`: kept Compare, Confirm, and Return shortcuts as well as the custom-step editor's keys. The editor handles its own keys in `settings/custom_steps.rs`. Clippy passed after this split.
- `crates/docket-core/src/settings/store/migration.rs`: an Install command is a move difference, just like custom steps. While settings are active, a saved command uses the Coordinator. Return to type keeps the saved command inactive, and comparison blocks a later move that would activate it. Copies for builds already underway carry no Install command from the old type. The [regression test first failed](evidence/r12-install-move-red.log) because the comparison found no differences, then passed with the fix.

## All 12 frames recaptured

The [replay](evidence/r12-capture.log) used private headless Sway, separate build targets, and the same 1200×1010 light output, crops, and made-up projects as round 11. It exercised the blocked comparison, confirmation, Return to type, [History](evidence/r12-history-with-move-and-return.png), and the no-command Install pane. All capture processes exited. No scratch window remains.

Exact changed pixels against round 11:

| Manifest frame | Before | After |
| --- | ---: | ---: |
| `not-moved-1600` | 36,895 | 15,160 |
| `before-after-1600` | 4,231 | 0 |
| `difference-1600` | 4,231 | 0 |
| `unreadable-type-1600` | 4,231 | 0 |
| `moved-return-1600` | 36,895 | 18,460 |
| `moved-last-1600` | 36,895 | 40,060 |

**All differences come from #654's Settings steps list.** It adds **Before the pull request** after **Try it** and **Custom steps** after **Install**. Each new row says **No custom steps** and adds 52 px, shifting the intervening rows down 52 px and the rows and note below both down 104 px. The list border and background extend with the new rows.

- In the three short **before** crops, the first new row appears. **Approve** and the **After the merge** heading move down. Only the **Install** label still fits at the bottom; its summary, the second new row, and the **Not yet here** heading are outside the crop.
- In the six tall Settings crops, both new rows are visible. The tall **before** crops now cut through the footer note. The **not moved** and **moved return** after crops end at **Releases**, above its summary and the footer. The **moved last** after crop still shows the footer note.
- The [pixel regions](evidence/r12-pixel-regions.log) put every change in the left list. The three after comparison screens, the headers, and the right-side panels are unchanged. No pixel change comes from the merge resolution, #651, #650, or #658.

The [pixel log](evidence/r12-pixels.log) confirms that the PNGs in the main checkout match the fresh captures. The filenames and manifest are unchanged.

## Checks

Cargo ran with `nice -n 19` and `CARGO_BUILD_JOBS=3`. Tests used `RUST_TEST_THREADS=3`.

| Command | Result |
| --- | --- |
| `cargo test -p docket-core --locked --lib`, filters `settings`, `rules`, `pull::receipt::store`, and `custom_step_results` | 92, 32, 27, and 3 passed |
| `cargo test -p docket-cli --no-default-features --locked --test settings --test receipt --test guard` | 11 settings, 70 receipt, and 2 guard tests passed |
| `cargo test -p docket-window --locked --lib`, filters `view::picker::settings`, `input_tests::projects`, and `drawer` | 16, 60, and 5 passed |
| `python3 -B -m unittest discover -s scripts -p test_gate_slot.py` | 23 passed |
| `python3 -B -m unittest discover -s .agents/skills/verify-merge` | 4 passed |
| `.agents/skills/verify-merge/verify-merge.py` with the local hooks and Pi guard | [Exit 0](evidence/r12-verify-merge.log). All three guards switched. 441 file sets and 137 command checks, zero discrepancies. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Passed |
| `cargo fmt --all --check`, `git diff --check`, and `docket check` | Passed. Docket reported no errors and existing ticket-state warnings. |

The full publish gate and a move of a real project were not run.

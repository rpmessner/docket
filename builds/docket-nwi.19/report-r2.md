# docket-nwi.19: Project order in the Projects menu

The Projects menu shows build order numbers on the left and the approved Arrow pair beside Park and Pin. The arrows save to `[builds].order` immediately. A failed save keeps the old order and shows the reason below the affected row. Parked rows are unchanged. Watch-only rows follow the build projects and keep Park and Pin, but have no numbers or move arrows because the Go queue does not rank them.

## Evidence

Captured: 3dc6286fabc6f51c23a8a45165990188bb841be5 43d8899f2137d4de7c8138e6340bf4a690035867

| Approved change | Before | After |
| --- | --- | --- |
| Numbered | [before](evidence/compare/numbered/before.png) | [after](evidence/compare/numbered/after.png) |
| First-last | [before](evidence/compare/first-last/before.png) | [after](evidence/compare/first-last/after.png) |
| Unlisted | [before](evidence/compare/unlisted/before.png) | [after](evidence/compare/unlisted/after.png) |
| Error | [before](evidence/compare/error/before.png) | [after](evidence/compare/error/after.png) |

The pairs use the same 1198 × 760 rendered GPUI window size, fixture data, and crop. The before images render the integration tip with a capture-only test. The before error fixture has no arrow to try, so the old menu shows no save message. The after error fixture blocks a real write by placing a directory at the settings path. The rendered reason differs from the mockup's read-only example.

- Red: all five original state checks failed before the product changes. The watch-only test also failed before watch rows were excluded. The filtered move test caught an unneeded number on an untouched unlisted row.
- Green: 30 project tests passed on `43d8899f`, including the nine order tests. The tests click the rendered arrows, reread the saved settings, and run the Go queue's rank function. Birch becomes first on the next rank read. A stale order cannot overwrite a newer order, and a concurrent change to the build limit survives the move.
- Visual review: numbers and names scan as separate columns. The 3 px gap keeps the arrows together and the larger gap separates them from Park. Text and warning colors use existing theme roles, and the error is explicit without color. The [520 px capture](evidence/compare/raw-after/offscreen-fixture-order-long-name-520.png) shows the name truncating before the controls. The disabled endpoints and blank place beside Aurora match the pick. The footer still says `↑ ↓ Move`; the picked copy is unchanged, though the keys move selection, not project order.

## Review notes

- **Standards:** Fixed a test-only argument warning and denied arithmetic in a test. Focused Clippy passed. The move uses the existing picker and settings edit path, with no new store or dependencies.
- **Spec:** Fixed the unlisted and watch-only cases before the final gate. Single-project, Parked, and overflow behavior have rendered regression checks. The branch adds a tooltip and accessible name to each arrow. No open findings against the approved pictures.
- **Risk:** The settings lock checks the prior order before it writes, and the existing atomic replacement preserves other settings. A rendered test proves refusal of a stale move, preservation of an unrelated limit change, and recovery from a failed save. No open Critical or Important findings. Screen-reader and macOS behavior were not exercised. The native preview rendered on a private Wayland compositor, but automated compositor clicks did not reach the menu. The rendered GPUI tests cover the clicks and save behavior instead.

## Final gate

The full gate passed at `ad32a84b5e8db30bbb4ab1d694153a344da4e077`, which included integration tip `fd7d5635`. Exact recorded command:

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.19 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-nwi.19: ok
gates feat/docket-nwi.19-project-order: ok
```

The coordinator directed a clean merge of `3dc6286f`, followed by focused tests and recapture rather than another full gate. At merged HEAD `43d8899f2137d4de7c8138e6340bf4a690035867`, `cargo test --locked -p docket-window input_tests::projects` passed all 30 tests and `cargo build --locked -p docket-cli` succeeded. Both ran with `nice -n 19`, `CARGO_BUILD_JOBS=3`, and the isolated target `.pi/target-after`. `git diff --check` passed and the worktree is clean. Main-checkout `docket check` reported no errors and unrelated warnings.

Build commits: `652cac29`, `638e3ea2`, `4ce96a9b`, `ad32a84b`. Clean integration merges: `a709b108`, `43d8899f`. No push, PR, or merge into the integration branch from this build. No product work remains in this brief.

Herdr terminals for close-out: `t3h3`, `t3h7`, `t3hb`, `t3hc`, `t3hg`, `t3hh`, `t3hq`, `t3hv`, `t3hx`, `t3j6`, `t3jd`, `t3jg`, `t3jp`, `t3jq`, `t3jt`, `t3jv`, `t3jw`, `t3jx`, `t3k0`. All finished. No scratch window remains.

## Try it

Native window on Linux Wayland. No preview unit, URL, database, or browser walkthrough. This command seeds five disposable projects in separate XDG directories and opens the merged binary without changing your settings:

```sh
python3 ~/dev/utils/docket/builds/docket-nwi.19/evidence/try-project-order.py ~/dev/utils/projorder2/.pi/target-after/debug/docket
```

Open **Projects**. Click the up arrow beside **birch**. Birch should become place 1 without closing the menu. **aurora** stays unnumbered under the numbered rows, and **lagoon** stays under **Parked**. Close the window to remove the scratch settings. The preview launch and display passed on the merged binary. [Native startup screenshot](evidence/native-preview-final.png). No video was recorded.

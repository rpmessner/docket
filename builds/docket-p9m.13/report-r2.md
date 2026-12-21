# docket-p9m.13: Pull request rows

## What changed

- A carried approval shows **Approved** and puts `Approval carried from <short SHA>` below the **Approved on Local** receipt. It no longer adds a waiting item or offers Approve again.
- An open blocker appears in red below the status and does not disable Approve. A declared release target appears under **Other target branches** as **Managed on GitHub**, with no Approve or Send back.
- `Store::row_explanation(PullHead)` in `crates/docket-core/src/pull/receipt/store.rs` reads blocker and release facts apart from merge permission. It uses the existing blocker and target readers. `docket-p9m.20` can extend `RowExplanation` with typed requirements without adding fields to `docket pull show --json`.

The window reads a carry from the existing `Store::merge_verdict`. This ticket does not change the merge verdict, the CLI JSON, or the guards.

## Evidence

Captured: 1b77418e4fa020dde62be9b24967378f99176d11 ce8f2da2d6281581e9feb4fff10f2ededfb84b12

`evidence/manifest.json` lists four native before/after pairs: carry and blocker-plus-release, each at 1198×980 dark and 658×980 light. Both sides show **Needs you** and the current Board and pull-action layout. I inspected all four after captures against the picked rows. The blocker sits below the metadata, the filled Approve button stays on that card, and the release group has no action buttons. The carry text uses the same right-hand stack as the receipt, with a four-pixel offset from the base branch's new action inset. The red text uses the existing theme color, with 6.35:1 contrast in dark and 5.77:1 in light.

The capture uses a fictional Harbor repository, a real two-parent tip merge and receipt, and a local `gh` fixture. Before and after, `pull show --json` returned `approval_carried` with the receipt head for #17, `missing` with no `blockers` field for the unapproved #15, and `wrong_target` for #12. The last two verdicts did not prevent their row facts from appearing. All eight capture PIDs exited. No owner window was opened, driven, or captured.

### RED and GREEN

| Check | RED | GREEN |
| --- | --- | --- |
| `cargo test -p docket-window --locked carried_approval_is_receipted_at_the_new_head` | Status did not show Approved for a carried receipt. | Approved, no waiting item or Approve action, and the carry line below the receipt. |
| `cargo test -p docket-window --locked open_blocker_is_below_status_without_disabling_approve` | The blocker was not named. | The blocker is below the status and above the available Approve action. |
| `cargo test -p docket-window --locked release_pull_is_managed_on_github_under_other_targets` | The declared release target did not appear under Other target branches. | Correct group, label, and no approval, Send back, or waiting item. |
| `cargo test -p docket-core --locked --test merge_order` | The unapproved pull lacked blockers and the release target with `wrong_target` lacked a release fact. | All 12 tests passed in the focused run. Closing the blocker cleared the fact without an approval; the release fact did not alter `wrong_target`. |

The focused Pull buttons run passed all 33 tests. The final workspace gate reran the suite on the merged head, including the unchanged core carry and merge-order tests and CLI receipt tests. `python3 -B -m unittest discover -s .agents/skills/verify-merge` passed 4 tests. I did not run the separate cross-tool guard comparison. `docket check` reported `valid: true` and no errors.

## Review notes

- Standards: No open Critical or Important findings. Release refuses all three actions in the existing state machine. The window performs reads off the UI thread. The row explanation retains errors instead of treating them as an empty blocker list. Warning-denied Clippy passed.
- Spec: The picked status, placement, copy, and available actions are present at both sizes. Ordinary off-target rows keep their old behavior. The minor four-pixel carry inset difference is noted above. The Needs you navigation and action alignment came from the integration base, not this ticket.
- Risk: Row facts do not grant approval. The listing attaches facts to the listed head and only displays a carry for a positive carry verdict. The base-to-head diff contains no CLI or guard changes. The live scratch app and the existing Rust verdict tests checked the permission boundary. The separate cross-tool comparison and real GitHub were not checked.

## Final gate

Run from `~/dev/utils/docket`:

```sh
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.13 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh' --gate-timeout 5400
```

The initial 1800-second gate expired in the slot queue without running tests. The final run in `t4m0` exited 0 and printed:

```text
check_gate docket-p9m.13: ok
gates feat/docket-p9m.13-pull-rows: ok
```

`gates.json` records one command, `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, at `ce8f2da2d6281581e9feb4fff10f2ededfb84b12` against `1b77418e4fa020dde62be9b24967378f99176d11`, exit 0. The worktree is clean. Product commits: `b9292998` and `875cdea8`. Integration merges: `88e28d9c`, `748992b5`, and `ce8f2da2`. Publication remains with the coordinator. No push, PR, or merge into integration was made by this build.

## Try it

This is a native app. No devserve unit, URL, database, browser walkthrough, or video applies. Recreate the four after images in a new folder without opening a window on the owner's desktop:

```sh
E=~/dev/utils/docket/builds/docket-p9m.13/evidence
OUT=$(mktemp -d)
python3 "$E/capture.py" after ~/dev/utils/docket-p9m.13/target/p9m13-preview/docket "$OUT"
printf '%s\n' "$OUT"
```

Open the PNGs under the printed folder. The carry image names `3b74f24` under the receipt. The blocker-plus-release image names `harbor-21`, leaves Approve on #15, and puts #12 in Other target branches without Approve. The script seeds and removes its own scratch Git repositories and Wayland sessions.

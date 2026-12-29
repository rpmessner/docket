# docket-p9m.23 design round

**Requirements row (recommended):** Put who sent the PR back, when, and why below the requirement chips, before the Pictures list.

**Top banner:** Put the same receipt in an inset above the PR title so it is the first thing you see in the card body.

Both options remove **Send back** and put “Already sent back / Needs new commit” beside disabled **Approve on Local**. The pinned base `29730edb` has no Fitted header. No header change is included.

## What the fixtures show

The fixtures reproduce the **already-delivered** case as it looks on a card that has not yet seen the receipt. The automatic send-back cites a 9,509 px Before picture against an 8,192 px limit. The owner send-back shows a fictional owner, Alex, with a typed reason. Both Before cards still offer **Send back**; the proposals show what the card looks like once the listing knows the delivery already happened. They do not exercise a click or reproduce the separate stale-but-undelivered case. The ordinary PR stays unchanged.

## Visual review

The Requirements row keeps the PR title first and puts the receipt next to other blockers. The Top banner is faster to spot, but delays the title and adds 11 px. Its light fill is nearly the same as the card fill, so the leading stripe and status words matter. The new reason and the Pictures diagnostic repeat the dimensions on the automatic card; the Requirements row makes that repetition less prominent. The timestamp and two-line explanation beside Approve fit at both widths. Details, measured palette contrast, and findings by lens are in `builds/docket-p9m.23/evidence/design-pack.md`.

## Evidence

Picture folder: `~/dev/utils/docket-p9m.23-sendback/.pi/design/docket-p9m.23`.

- **Requirements row** maps to `requirements.png` locally and `requirements-row.png` on `pr-assets`. **Top banner** maps to `banner.png` locally and `top-banner.png` on `pr-assets`. Both use the same `before.png` for each change.
- Change order: Automatic send-back (1198 dark), Owner send-back (1198 dark), Automatic send-back (658 light), Owner send-back (658 light). Within each change: Before, Requirements row, Top banner. The two ordinary controls are local only.
- The native GPUI example and capture runner exited 0. The runner captured 1198 px dark and 658 px light windows in private headless Sway and cropped the cards without scaling. Four comparisons confirmed the ordinary card was pixel-identical across both options and both widths. The 12 published pins match the local PNGs byte for byte. All capture PIDs exited and the private runtime was removed.

Image: https://github.com/rpmessner/docket/blob/8108f02456cb007908b4d3c177de93079b81c000/docket-p9m.23/automatic-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8108f02456cb007908b4d3c177de93079b81c000/docket-p9m.23/automatic-1198-dark/requirements-row.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8108f02456cb007908b4d3c177de93079b81c000/docket-p9m.23/automatic-1198-dark/top-banner.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8108f02456cb007908b4d3c177de93079b81c000/docket-p9m.23/owner-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8108f02456cb007908b4d3c177de93079b81c000/docket-p9m.23/owner-1198-dark/requirements-row.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8108f02456cb007908b4d3c177de93079b81c000/docket-p9m.23/owner-1198-dark/top-banner.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8108f02456cb007908b4d3c177de93079b81c000/docket-p9m.23/automatic-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8108f02456cb007908b4d3c177de93079b81c000/docket-p9m.23/automatic-658-light/requirements-row.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8108f02456cb007908b4d3c177de93079b81c000/docket-p9m.23/automatic-658-light/top-banner.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8108f02456cb007908b4d3c177de93079b81c000/docket-p9m.23/owner-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8108f02456cb007908b4d3c177de93079b81c000/docket-p9m.23/owner-658-light/requirements-row.png?raw=true
Image: https://github.com/rpmessner/docket/blob/8108f02456cb007908b4d3c177de93079b81c000/docket-p9m.23/owner-658-light/top-banner.png?raw=true

## Review against `29730edb`

- **Standards: ready for mockup review.** No open Critical or Important findings. The prototype uses the actual listed card, kit controls, and palette. A draft let the normal Pull requests entry queue a refresh, which replaced the fictional picture error. The final fixture clears that request and supplies a Git-only app `PATH`.
- **Spec: ready for an owner pick.** No open Critical or Important findings. Both widths show the same fixture for Before and both options, with an unclipped reason beside Approve. Actor attribution and the owner’s reason are fixture data. This round does not define where production reads those fields.
- **Risk: prototype only.** The normal launch never initializes the example’s layout selector; the example initializes it in a separate process. The runner used private XDG directories and temporary fixture data and left no window or process running. No persistence, wire format, or approval policy changed. The new example export, fixture and rendering hooks must stay on the throwaway branch.

## Commit and checks

Throwaway HEAD: `17dd44644f003c9ccb2e60ed6b196357c17b98e4`. Worktree clean. No product gate or `closeout.py gate` command is listed for this mockup-only round.

- `nice -n 19 env CARGO_BUILD_JOBS=3 /usr/sbin/mise exec -- cargo build --offline --locked -p docket-window --example sendback_prototype` exited 0.
- `python3 crates/docket-window/examples/capture_sendback_prototype.py` exited 0; six native captures yielded 14 crops, including the two ordinary controls.
- `command /usr/sbin/mise exec -- cargo fmt --all --check` and `git diff --cached --check` exited 0. `docket check` in the main checkout returned `valid: true` with existing ticket warnings.

Remaining: owner picks a layout. Runtime stale-record refresh, draft preservation, actor/reason sourcing, and head-change handling belong to the later build and were not verified here.

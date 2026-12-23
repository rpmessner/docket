# Board and Graph: Open build keyboard focus

**Recommend Fix tooltip and Graph order.** Keep the existing Card shortcut from `docket-c9s.4`: the terminal icon opens a local build, and `Runs on studio` is plain text. Keep the existing keyboard ring. This is a design prototype only; no product change was published or merged.

## Tab order

- **Board, unchanged:** Existing Board controls and cards keep their order. In the fixture, Tab goes from the local ticket card to its terminal icon, then to the neighboring remote ticket card. Shift+Tab reverses that sequence. Board already does this on the base at both widths; the only Board change is the one-line keyboard tooltip.
- **Graph, proposed:** Batch approval when present → existing Graph toolbar (Epic map, epic picker, zoom/fit, Copy epic id in the fixture) → visible local build shortcut(s) → next existing control. In the pictures the next control is **All decisions** in the 1198 px split layout and **Pairing** in the 658 px narrow layout. Tab leaves the shortcut for that control, and Shift+Tab returns to it. No new stop on Graph nodes or remote labels. The existing rules that hide shortcuts on compact nodes and during the batch preview are unchanged.

## Why a pane-only group missed the stop

Graph’s batch approval button activates its preview on keyboard focus (`graph/batch.rs::prepare_batch`). The preview removes the shortcut from the rendered card (`graph.rs::Camera::shortcut_fits`), so GPUI’s next Tab computes the order without that handle. On the pinned base, Tab from **This epic · Approve 1** skipped the shortcut and landed on **By kind** at 1198 px and **Epic map** at 658 px. When focus leaves the batch button, the shortcut reappears; Shift+Tab from those controls could then reach it. A pane-only tab group doesn’t keep a hidden handle registered or ensure an intermediate stop before the shortcut. The old `28` vs. `20` trace didn’t identify the control at `28`, so this is a reproduced mechanism, not a claim about that exact historical handle.

The prototype groups the focused Graph pane and puts its toolbar between the batch button and the card surface. The toolbar gives the preview time to clear before focus can reach the shortcut. An early probe incorrectly suggested Board needed a detour: the short-lived virtual keyboard dropped some Tab keydowns. A 50 ms hold, with time for Wayland to connect and release, reproduced direct Board traversal. The Board path already uses `graph/map.rs::Viewport::map_keys`.

## What the pictures show

Option: **Fix tooltip and Graph order** (`fix-tooltip-and-graph-order`). Local files: `.pi/design/docket-c9s.9` in the design worktree. Every change pairs `before.png` and `fix-tooltip-and-graph-order.png`.

| Change | Before | Proposal |
| --- | --- | --- |
| `board-tab-1198-dark` | Board icon after Tab; the tooltip wraps down the card. | Same focus and ring; one-line tooltip. |
| `board-tab-658-light` | Board icon after Tab; the tooltip wraps down the card. | Same focus and ring; one-line tooltip. |
| `graph-shift-tab-1198-dark` | After Tab from batch approval, focus is on By kind, not the icon. | Shift+Tab from All decisions focuses the icon. |
| `graph-shift-tab-658-light` | After Tab from batch approval, focus is on Epic map, not the icon. | Shift+Tab from Pairing focuses the icon. |
| `board-card-1198-dark` | Existing card focus, immediately before the icon. | Same card focus and order. |
| `board-card-658-light` | Existing card focus, immediately before the icon. | Same card focus and order. |

## UX critique

- **Ring and hierarchy:** The runtime ring matches c9s.4’s existing `kit::ring` exactly. The accent halo measures 6.98:1 against the dark card and 6.73:1 against the light card on both panes. The card’s filled focus and the shortcut’s ring are easy to tell apart. The halo also reads separately from the amber Building border on Graph. No alternative ring is needed.
- **Tooltip and composition:** The original `Open build in Herdr` label inherits the button’s width and wraps into a column. The prototype keeps the standard `Tip` style and exact words, but the above-button position is a local focus-overlay choice, **not** the kit’s normal hover placement. It leaves both card titles and the remote label visible. On Board it covers part of the **Building** lane header while the shortcut is focused (most noticeable at 658 px). The hover tooltip and Work approvals are untouched. The real build should test that trade-off on representative Board rows before settling the anchor.
- **Order and affordance:** The Board title and its secondary action remain adjacent in the order. Graph no longer skips a visible local build in a forward pass after the batch preview. The same boundary works in reverse, consistent with the normal Tab/Shift+Tab convention. The remote label looks and behaves like metadata.

## Evidence and review

- **Standards:** Reviewed `7a422b75…5367a634`. No new focus state, shared key-handler changes, or lint exceptions. Only `crates/docket-window/src/graph.rs` and `crates/docket-window/src/open_build.rs` changed. The focused Graph group leaves the map view alone. No Critical or Important finding in the prototype diff.
- **Spec:** Private headless Sway with fake Atlas tickets and fake Herdr, `grim` screenshots at 1198 dark and 658 light. Verified Board card → icon → remote card and reverse; Graph batch → toolbar → icon → next control and reverse; both crops show real focus. Did not test live Herdr, compact Graph focus, other panes, or the full workspace suite. The matched before/after crops contain no drawn ring or edited pixels.
- **Open finding for the real build:** One Enter key press recorded **two** identical `do agent.focus --terminal t7` calls in the prototype on both panes and widths. Reproduced on the pinned base on both panes. It is not introduced by this diff. Pin one call per activation and fix the duplicate in the real build or file it separately. No real terminal was focused.
- **Real-build test:** At the GPUI input seam, keep genuine rendered controls and a batch-ready ticket. Pin Board card → icon → next card and the reverse, and Graph batch → toolbar → icon → next control → Shift+Tab back to the icon. Force a redraw between key events so the preview actually removes and restores the shortcut. Assert remote text, compact nodes and the Graph node itself never enter the order. Check the tooltip text fits on one line and use the fake Herdr recorder to assert exactly one call on Enter. Repeat the traversal in native Sway at both widths.

Prototype commit: `5367a634d4c7cb2f9c092c6eb9ef1bcdb9761cbc`. `nice -n 19 env CARGO_BUILD_JOBS=3 /usr/sbin/mise exec -- cargo build -p docket-cli --locked` and the final native probes exited 0. Format check, `git diff --check` against the base, and `docket check` passed; docket reported existing ticket warnings. No final product gate or closeout record, per the design-only brief and coordinator. No preview, test agent, or scratch window remains. Exited Herdr terminals: `t7b8`, `t7bf`, `t7bq`, `t7bs`, `t7bt`, `t7bv`, `t7bw`, `t7bx`, `t7by`, `t7c0`, `t7c2`, `t7c5`, `t7c6`.

## Design question

[design-question.json](design-question.json): Is the one-line Board/Graph tooltip, with the existing Board order and the proposed Graph order, the focus treatment you want? The [design pack](evidence/design-pack.md) has the flow and image captions.

## Pinned pictures

All 12 PNGs at `ccc85634d8c03484c7a1ca6c1a90d12e2864da0a` byte-match the local crops.

Image: https://github.com/rpmessner/docket/blob/ccc85634d8c03484c7a1ca6c1a90d12e2864da0a/docket-c9s.9/board-tab-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ccc85634d8c03484c7a1ca6c1a90d12e2864da0a/docket-c9s.9/board-tab-1198-dark/fix-tooltip-and-graph-order.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ccc85634d8c03484c7a1ca6c1a90d12e2864da0a/docket-c9s.9/board-tab-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ccc85634d8c03484c7a1ca6c1a90d12e2864da0a/docket-c9s.9/board-tab-658-light/fix-tooltip-and-graph-order.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ccc85634d8c03484c7a1ca6c1a90d12e2864da0a/docket-c9s.9/graph-shift-tab-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ccc85634d8c03484c7a1ca6c1a90d12e2864da0a/docket-c9s.9/graph-shift-tab-1198-dark/fix-tooltip-and-graph-order.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ccc85634d8c03484c7a1ca6c1a90d12e2864da0a/docket-c9s.9/graph-shift-tab-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ccc85634d8c03484c7a1ca6c1a90d12e2864da0a/docket-c9s.9/graph-shift-tab-658-light/fix-tooltip-and-graph-order.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ccc85634d8c03484c7a1ca6c1a90d12e2864da0a/docket-c9s.9/board-card-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ccc85634d8c03484c7a1ca6c1a90d12e2864da0a/docket-c9s.9/board-card-1198-dark/fix-tooltip-and-graph-order.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ccc85634d8c03484c7a1ca6c1a90d12e2864da0a/docket-c9s.9/board-card-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ccc85634d8c03484c7a1ca6c1a90d12e2864da0a/docket-c9s.9/board-card-658-light/fix-tooltip-and-graph-order.png?raw=true

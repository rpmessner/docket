# Links and folds follow-up

Inline links now start at their container’s content edge. The Review desk’s Results link aligns with the queue heading. The header’s History and Open decisions links and the queue menu rows keep their deliberate inset. Routes and actions are unchanged.

Captured: eef5ea3dc9affd0b768b6accd80a50fbaab1678b 5e019222b222a1dc26af16df8108ee417946fa97

The [evidence manifest](evidence/manifest.json) points to fresh 1600 × 900 pairs. Both sides use normal app builds in the same private Sway session, with the same harbour fixture, light theme, fake forge, and offline Herdr endpoint. The original [control inventory](report-r2.md#control-inventory) still applies.

## Try it

Open Backlog with the Review desk visible. The left edge of Results should line up with All decisions below it. Click Results, then the left-arrow link to return. The History links stay where they were.

## Checks

- The new GPUI check failed at 658 px with the Results caption 8 px too far right. All six routing tests then passed, including alignment at 658 px and 1600 px. In the [native desk capture](evidence/r3-desk-links-after.png), OCR finds Results at x=1058 and All decisions at x=1057; GPUI confirms both captions start at the same layout edge.
- Compared all nine 1600×50 footer crops, including the three companion views. Each before/after comparison had zero differing pixels. In private Sway, Enter reopened the Backlog heading and Space folded it again. No scratch windows remain.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0; all 1,271 window tests passed. `docket check` returned valid with unrelated ticket warnings.

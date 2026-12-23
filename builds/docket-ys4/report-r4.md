# Epic parking: round 4 recapture

Captured: 679b574191c8939b34a607dca786712578865c73 1804fac30f24248674626b6923fd3f271f99c97e

Visual change: docket-ys4/action — Move to Backlog on the epic’s Board row.

Visual change: docket-ys4/confirmation — Inline review shows 7 tickets moving, 1 staying approved, and 2 running builds that will not be stopped.

Visual change: docket-ys4/undo — The Board receipt offers Undo after parking the group.

Visual change: docket-ys4/bring-back — Backlog shows one card with Bring back epic.

## Changed and verified

Merged the cached `origin/main` cleanly as `chore(docket-ys4): merge main into feat/docket-ys4-park-epic`. No product edits beyond the merge. Rebuilt both pinned revisions with `cargo build -p docket-cli --locked` and replayed the unchanged `.pi/ys4/capture.py` and `pair.py` in private headless Sway. Same fictional harbor fixture, 1198 px dark above 658 px light, and same left-pane crops. No owner window was opened or driven.

The After replay clicked Move, confirmed, Undid, parked again, and clicked Bring back epic at both sizes. Its disk assertions verified that the epic and seven children went to Backlog, the independently approved child and second epic retained approval, and both restoration paths emptied the fixture Backlog. The two building entries were fixture statuses, not live builds.

Replaced the four Before/After pairs and both supplemental action crops in `builds/docket-ys4/evidence/`; rewrote `manifest.json` with the same four keys and filenames. All ten published PNGs matched their staged captures byte for byte. `git diff --check` passed, the worktree was clean, and `docket check` reported no errors.

## Pixel differences from the accepted After images

`magick compare -metric AE`, accepted round 3 vs round 4. The installed ImageMagick reports fractional AE; exact decoded RGBA pixel counts are listed separately. Bounds below are inclusive, in the paired images.

| Change | AE (normalized) | Exact changed pixels | Where |
|---|---:|---:|---|
| action | 10.0108 (1.97511e-05) | 98 | Building spinner: 48 dark at x599–608/y106–115, 50 light at x476–485/y443–452 |
| confirmation | 11.1412 (1.57611e-05) | 100 | Building spinner: 50 dark at x599–608/y106–115, 50 light at x476–485/y576–585 |
| undo | 21.2216 (3.83426e-05) | 200 | Building spinners in the Active epics and Outside epics legends: 49 each dark at x599–608/y158–167 and y289–298; 51 each light at x476–485/y526–535 and y657–666 |
| bring-back | 0 (0) | 0 | Pixel-identical |

The two supplemental action crops have the same 48 dark and 50 light changed pixels (AE 5.16569 and 4.8451). Every differing After pixel is part of the animated Building glyph or its antialiased edge. Main did not cause these differences: `theme/widgets.rs` is unchanged from the accepted head, and replaying the old accepted binary again produced differences in the same bounds and nowhere else (AE 9.86569, 8.90784, 21.7843, 0 in manifest order). The only other recapture variation was on the **Before** Backlog frame, where the fixture park date advanced to Dec 23. No new deviation from the picked design; the previously accepted second-row action remains.

## Review notes

- **Standards:** The topic’s added and removed lines against the new base match its pre-merge diff. Board/Backlog and epic-park modules are unchanged by the merge. No new rules, suppressions, or conflicts to resolve. No open findings.
- **Spec:** The native replay and crops verify the Board row, inline counts, Undo receipt, and single Backlog epic card. No new difference from the accepted design. Epic lane Board, List, Graph, and Timeline remain out of scope.
- **Risk:** No change to the topic’s persistence or receipt format. Running the merged app against scratch ticket files verified group isolation and both successful restore paths. This recapture did not rerun specialized stale/superseded receipt, partial restore, keyboard, or one-ticket regression tests; those were run in round 3. No live-build check.

## Final gate

Not run, per the round 4 brief. Publish owns the gate for `1804fac30f24248674626b6923fd3f271f99c97e`. No push. Command terminals `t775`, `t778`, and `t77b` exited; no child agents or private Sway/Docket windows remain.

## Try it

In the desktop app, choose **Move to Backlog** on an approved epic’s Board row. Review the counts, confirm, and try **Undo**. Park it again and open **Backlog** to try **Bring back epic**. To replay the fictional fixture privately from the build worktree, run `python3 .pi/ys4/capture.py .pi/ys4/r4-after .pi/ys4/r4-after-raw`. The script creates and removes its own scratch repo and compositor; no web preview, database, walkthrough JSON, or video applies.

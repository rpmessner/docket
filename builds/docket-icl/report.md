# docket-icl — picture failures, mockups only

I recommend **Picture list**. When one picture is too large and another fails to download, Retry sits on the download row. The coordinator can see which picture to replace without waiting for another check. Inline reason saves height, especially at 1198.

## UI and evidence

Static offscreen renderings of expanded cards with fictional pulls, not GPUI captures. Folder: `~/dev/utils/docket-picreason-round/.pi/design/docket-icl/`. Both options use the default theme, bundled Geist and SVGs, the existing evidence panel and 32 px Retry. Pink means too large, yellow download failed, blue retrying, green design evidence ready. Each has words as well as colour. Retry is disabled while trying. Initial checking and unmarked pulls stay as today.

Both options map to the same four changes, in order: `size658`, `size1198` (oversized alone, then oversized plus a failed download); `retry658`, `retry1198` (download failed, trying, then the normal checklist). Each stack reads top to bottom. Widths are pixels.

### A — Inline reason

One message in the existing failure slot. At 658 the fix wraps intact below the reason. Retry applies only to failed downloads.

Image: https://github.com/rpmessner/docket/blob/9e1d199e5a462ce2cf581e4b7bc3910f465cd8cc/docket-icl/size658/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9e1d199e5a462ce2cf581e4b7bc3910f465cd8cc/docket-icl/size1198/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9e1d199e5a462ce2cf581e4b7bc3910f465cd8cc/docket-icl/retry658/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9e1d199e5a462ce2cf581e4b7bc3910f465cd8cc/docket-icl/retry1198/inline.png?raw=true

### B — Picture list

One row per picture. Lucide x, refresh-cw and loader-circle distinguish replacement, retry and work in progress. At 658 the reason sits under the picture name. At 1198 the reasons align in a second column.

Image: https://github.com/rpmessner/docket/blob/9e1d199e5a462ce2cf581e4b7bc3910f465cd8cc/docket-icl/size658/list.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9e1d199e5a462ce2cf581e4b7bc3910f465cd8cc/docket-icl/size1198/list.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9e1d199e5a462ce2cf581e4b7bc3910f465cd8cc/docket-icl/retry658/list.png?raw=true
Image: https://github.com/rpmessner/docket/blob/9e1d199e5a462ce2cf581e4b7bc3910f465cd8cc/docket-icl/retry1198/list.png?raw=true

## Why Retry appears to do nothing

Source: `ce9aa6222badb3aa9e5f71476740ffed2fd13da1`. Window references below are under `crates/docket-window/src/`.

- `pulls/design.rs:112–132` stops at the first load error and replaces its reason with the change, side and filename. At 2396 by 3920 the picture has 9,392,320 pixels, 392,320 over the limit. Another download cannot change that.
- Both the local list row and expanded card call `pull_row` and `evidence_panel` (`pulls/view.rs:316,451,818`, `pulls/checklist.rs:105–148`). Every Failed result gets Retry. Checking shows generic progress. Gaps can also draw the checklist. The combined list instead says “Checking design evidence” for unavailable evidence without gaps (`pulls/view.rs:201–202`, `pulls/decision.rs:23–31`). The screenshot viewer and send-back delivery retries are separate controls.
- Clicking Retry calls `fetch_pulls(Manual)` across eligible repos, bypassing the delay, subject to the refresh machine (`pulls.rs:233–252`, `pulls/refresh.rs:104–149`). A fresh listing reattaches reviews and runs validation again. Completion only updates the same checking review by Arc identity (`pulls/design.rs:98–185`). There is no per-picture retry status.

## Failure inventory

**Replace or correct the evidence, no Retry:**

- `pulls/images.rs:18,40–71`: unrecognized bytes, unsupported format (decoder accepts PNG, JPEG, WebP, GIF), invalid header/decoder creation, width or height over 8192, 64 MiB decoder allocation limit, zero or over 9,000,000 pixels, failed frame decode. Some limits currently surface as generic invalid/decode errors. Do not invent dimensions when the decoder cannot read them.
- `pulls/images.rs:73–130`, `pulls/forge/image.rs:1–48,111–150`, `crates/docket-platform/src/checkout.rs:84–91`: rejected GitHub URL or response **at least** 8 MiB. A bad cache entry falls through to fetch; failed cache writes do not fail a decoded picture. Validation supplies no local roots, so the pinned local Git shortcut is not used here.
- `crates/docket-core/src/design_review.rs:161–226,244–315`, `question/design.rs:90–94` and `forge.rs:313–325` in that crate: missing or malformed Evidence/Before/After, invalid same-repo pin or path, reused proposal mockup, duplicate or ambiguous images, more than 16 captures. These are checklist gaps, as are ticket, design approval, visual change and capture revision mismatches. No images or too many skip image loading; Checked does not erase gaps. `pulls/design.rs:33–60`, `pulls/images.rs:180–207`: a required image outside the viewer’s first 16 distinct eligible Markdown images fails even if the table parsed. Move it into view.

**Retry can help:** `pulls/forge/image.rs:135–150`, `pulls/forge.rs:120–135`, `crates/docket-core/src/forge.rs:96–123`: download interrupted, GitHub offline/unavailable or 12-second timeout. The generic unavailable result also covers unclassified nonzero exits and unreadable stderr. It cannot prove an HTTP failure was temporary. A confirmed missing pinned file needs replacement, not endless retries.

**Fix setup or refresh the listing, not the picture:** same fetch path distinguishes missing gh, start failure, sign-in and missing remote. `pulls/design.rs:33–60,98–115`, `pulls/images.rs:113`, `pulls/refresh.rs:134–141` also cover unreadable tickets/answers, origin mismatch, absent or uncreatable cache and stale PR data. None is proof of a corrupt picture.

## Coordinator notice (proposed, not sent)

`[docket] atlas #342 sent back: design evidence: atlas-48p/review-queue Before: Too large: 9392320 pixels. Limit: 9000000. The coordinator must replace it. at 81dcb37. Run: docket pull sent-back https://github.com/example/atlas/pull/342`

For a download the corresponding reason is `atlas-48p/filter-drawer After: Download failed.` Numbers omit grouping commas because `crates/docket-core/src/question/delivery.rs:81–92,125–149` sanitizes each field. The current record only includes review gaps (`pulls/forge/row.rs:112`). A load failure alone maps to Checking, which refuses Send back (`pulls/decision.rs:5–31`, `pulls/view.rs:849–876`). Include the reason when a send-back is otherwise available; this example is wording, not a new route or an automatic send. A standalone notice would require a separate decision.

## Review and gate

- **Standards:** empty three-dot diff and log against the brief base. No product code to review. Reviewed the ignored artifacts directly. Fixed minor colour and typography issues: tinted the GitHub mark with muted ink and kept the replacement instruction together. State contrast against the panel ranges from 7.08:1 to 12.91:1. No brand guide present.
- **Spec:** both widths, both options and all five states inspected. Fixed mixed-state action alignment and strengthened the active Retry border. The law of proximity puts Retry at the failed download, away from the permanent problem. No remaining hierarchy, composition, density or affordance blockers. A trades scanability for height. No Critical or Important findings open.
- **Risk:** no persistence, public API, wire, shared config or concurrency changes. A real build must retain multiple errors, distinguish transient failures and guard late completions. Preserve approval recheck and Send back eligibility. No behavior verified by a static mockup.
- **Gate:** render reported Geist loaded and no horizontal overflow on all eight sheets. ImageMagick found eight unique PNGs, largest 1198 by 705, all under 71 KB. All eight local Git blob hashes match `pr-assets` commit `9e1d199e5a462ce2cf581e4b7bc3910f465cd8cc`. Main checkout `docket check`: valid true, errors [], unrelated claimed-without-running warnings. No product tests or Rust gate per design-only brief. No prototype commits, scratch terminals, windows or services left running.

Remaining: owner pick on `docket-q-3a04a7d50800b138`, then a separate implementation and verification round. Nothing on this branch merges.

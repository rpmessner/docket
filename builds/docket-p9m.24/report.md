# Send-back reason: design round

## Pick a layout

- **Inline composer:** Send back opens a reason field beneath the action row; Cancel closes it and Send submits even when the field is blank.
- **Always-visible field:** A one-line reason sits beside Send back, which still sends with one click whether or not you typed anything.

**Recommendation: Inline composer.** It adds a click when sending back, but avoids adding a form row to every blocked card. Pick Always-visible field if retaining one-click sending matters more.

Both options use the same Requirements-row receipt. The owner case says “Sent back by Alex,” with the typed reason if there is one. The automatic case says “Sent back automatically” and shows the recorded picture-size rule. Old records keep “Sent back,” the timestamp and the saved blocker. Nothing moves above the card title or below Pictures.

## Record format proposal

Keep `<head>.json` as it is. Older Docket binaries **reject** extra keys in `sent_back::Record` (`#[serde(deny_unknown_fields)]`); making the new keys optional helps the new reader read old records, not the other way around. Put optional `sender` (owner identity, not the delivery recipient), `reason` (trimmed owner text, omitted if blank) and `automatic` (set by the automatic writer) in a versioned `<head>.receipt-v1` companion. The old reader only opens or lists `.json` records, so it still reads the same canonical record. A new reader pairs the companion by PR, head, and attempt timestamp under the existing head-lock protocol. Missing, stale or unreadable metadata falls back to the old receipt. A retry reuses the original metadata; the automatic line uses saved blockers, not a fresh check. No backfill and no changes to the notice, refusal rules or Approve.

The files live in the recording machine’s Docket data directory, not in Git. For a paired machine, the recording peer reads the companion and sends a separate optional metadata field beside `sent_back` in `PullDetails`, leaving the strict nested record unchanged. A peer that lacks the field keeps the legacy receipt. A different checkout cannot recover the reason from the forge alone. Mixed-version disk and peer reads still need verification in the implementation round.

## UX critique

- **Inline composer:** The PR title remains the entry point. The inset groups the field, Cancel and Send; the chevron separates the disclosure from the action that sends. The 1198 dark card grows 126 px only while open. The added click is a minor efficiency cost; the real build should autofocus the field and return focus on Cancel or Escape.
- **Always-visible field:** The label remains visible over the field, and the 8 px field-to-button gap makes the two read together. The 1198 dark card grows 60 px every time. Less interaction, more scanning, and no exit before a blank click; keep Send last in tab order and don’t submit on Enter in the field.
- **Both:** The native 12–13 px card scale fits at both widths, with colored outlines and labels that do not depend on color alone. The receipt heading, subdued timestamp and separate reason/blocker lines scan without clipping. The automatic rule repeats in Pictures, but the receipt records why this head was sent back; Pictures shows where to fix it. No brand review: no repo brand-reference files. No live interaction or accessibility test was run.

## Evidence and review

- Captured 16 native card crops in a private headless Sway at 1198 dark and 658 light. The p9m.23 automatic dark baseline and legacy dark and light baselines are pixel-identical to the corresponding round-3 receipt captures. All 16 files in the pinned asset commit match the local captures byte for byte. All fixture PIDs exited; no scratch Docket window was on the desktop.
- Prototype commit: `5a4862d836c6befa8f1f9ef34c9953ef02418988`. The [`design pack`](evidence/design-pack.md) records the data, state and flow. TLC checked 25 states, 53 steps, six invariants and no deadlock; the model is not an implementation test.
- **Standards:** Fixture-only render hooks and inert new controls; no persistence or notice code changed. `cargo fmt --all --check` and `git diff --check` passed. No open Critical or Important findings for the disposable branch. Production behavior was out of scope.
- **Spec:** Both entry layouts and all five requested states are pictured. The legacy dark baseline also shows the unchanged dark result. The view stays at the p9m.23 Requirements row. Nothing pushed or merged by this build. Keyboard and real notice delivery were out of scope.
- **Risk:** A direct extension to the strict record would break existing readers. The companion and paired transport are proposals only; check old/new readers, retries and missing metadata before shipping. No production format change to review here.
- **Final gate:** None for this design round. The offline native fixture build and capture exited 0 (`t6s0`); main-checkout `docket check` reported 0 errors and 49 existing ticket warnings. Build/capture terminals `t6rp`, `t6rr`, `t6rv`, `t6rz`, `t6s0` have exited. No child agents or preview.

## Images

Image: https://github.com/rpmessner/docket/blob/f500be7fcd26c83e9638f1f2a3eef5eb10ad7fbb/docket-p9m.24/reason-entry-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f500be7fcd26c83e9638f1f2a3eef5eb10ad7fbb/docket-p9m.24/reason-entry-1198-dark/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f500be7fcd26c83e9638f1f2a3eef5eb10ad7fbb/docket-p9m.24/reason-entry-658-light/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f500be7fcd26c83e9638f1f2a3eef5eb10ad7fbb/docket-p9m.24/owner-with-reason-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f500be7fcd26c83e9638f1f2a3eef5eb10ad7fbb/docket-p9m.24/owner-with-reason-1198-dark/receipt.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f500be7fcd26c83e9638f1f2a3eef5eb10ad7fbb/docket-p9m.24/owner-without-reason-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f500be7fcd26c83e9638f1f2a3eef5eb10ad7fbb/docket-p9m.24/owner-without-reason-1198-dark/receipt.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f500be7fcd26c83e9638f1f2a3eef5eb10ad7fbb/docket-p9m.24/automatic-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f500be7fcd26c83e9638f1f2a3eef5eb10ad7fbb/docket-p9m.24/automatic-1198-dark/receipt.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f500be7fcd26c83e9638f1f2a3eef5eb10ad7fbb/docket-p9m.24/owner-with-reason-658-light/receipt.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f500be7fcd26c83e9638f1f2a3eef5eb10ad7fbb/docket-p9m.24/owner-without-reason-658-light/receipt.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f500be7fcd26c83e9638f1f2a3eef5eb10ad7fbb/docket-p9m.24/automatic-658-light/receipt.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f500be7fcd26c83e9638f1f2a3eef5eb10ad7fbb/docket-p9m.24/legacy-658-light/receipt.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f500be7fcd26c83e9638f1f2a3eef5eb10ad7fbb/docket-p9m.24/legacy-1198-dark/receipt.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f500be7fcd26c83e9638f1f2a3eef5eb10ad7fbb/docket-p9m.24/reason-entry-1198-dark/beside.png?raw=true
Image: https://github.com/rpmessner/docket/blob/f500be7fcd26c83e9638f1f2a3eef5eb10ad7fbb/docket-p9m.24/reason-entry-658-light/beside.png?raw=true

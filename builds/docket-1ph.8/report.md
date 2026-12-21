# Review desk — docket-1ph.8

Design: docket-1ph.8 docket-q-c47214c949c64a29 4ab8d6946225d257fcc1c945ea77105ce72a5205c20f26934a029ec81c9d8a17 Review desk as pictured

## Phase 2 implementation

The Local panel now opens Review desk. At a wide pane width, the queue stays beside the selected reader. At 658, the queue and reader take turns; the back control restores the source queue. History opens directly to answered questions. Set-aside questions live separately and do not add to Open counts or display a Needs you chip. A reopened question shows its dates and earlier answer. Choosing a design option changes the preview; Confirm pick is the only action that submits the choice.

Existing question, step, pull and Go writes still go through their original guards and receipts. The ticket finder, app footer, Far/watched screens and Results reader are outside this change. The action map under the Phase 1 checkpoint is also the implementation map.

## Publication review follow-up

The design pick footer now contains only **Ask for more evidence**, **Not now**, and **Confirm pick**. The write-in path is still available: scroll past the options to **Or write an answer**, then use **Send written answer** under the editor. It records a written answer, not a design pick. **Chat about this** stays available in that part of the reader. The desk uses outlined secondaries for Ask, Not now, written design replies and Chat. For a text question, including in Set aside, **Send answer** is still the primary action. No changes to the detailed or remote question controls.

The original bug reproduced in the native reader test (`t5bx`); the focused rerun (`t5bz`) passed all 35 tests. The design tests confirm that previewing does not publish, that Confirm pick records the chosen option, and that the inline write-in still works at both widths. Visually checked the recaptured design and Set aside footers at 1198 dark and 658 light.

## Differs from the pictures

- The native desk uses Docket’s controls and keeps existing metadata, ticket links, filter chips and Chat actions. It opens with no item selected. All decisions retains a separate To read group below actionable work; its header count excludes mail.
- The design fixture contains two picture changes rather than one. On a narrow pane, scroll to the full option list; Confirm pick stays in the action rail. The viewer link names the number of pictures and keeps image retry and comparison controls.
- History preserves the existing search filters and the All projects project chooser. The detailed Go and pull queues remain available via Review work approvals and Review pull requests. Their compact header avoids moving the older controls under the pointer.
- A healthy pull shows a disabled Send back with the blocker requirement beside it. The native step and pull fixture rows use lighter evidence than the mockups; the existing rich-step, pull-checklist and evidence-viewer tests cover those actions. Narrow captures also retain the shell’s Tickets/Decisions control.

## Native evidence

Before is integration `5577bb763e96cd1b3390ed2819405d412f19b763`. After is `f57bb01aefbdbc4245137fa3a50554dfe66cb397`, which includes that integration tip. Both were rendered by the native GPUI test harness, using the same synthetic record scenario and image fixture. The 1198 dark right pane is measured inside a 1758-wide window; the 658 light case is the full narrow window. Raw captures are under `evidence/native/`. The eight Before/After sheets under `evidence/comparisons/` crop and pair the two measured widths. `evidence/manifest.json` names the exact eight approved changes for publication; it contains new native captures, not the approved SVG mockups. All eight pairs were refreshed, including `01-design-question`, `02-other-questions` and `07-history` (Set aside). Before used the archive at the pinned tip with only the capture harness and fixtures overlaid. After used the distinct workspace test binary on the final feature head.

## Review notes

- **Standards:** reviewed the branch changes against `ee9052dd` and separated the already-merged integration changes. The desk and popup use declared transition tables; selection and scroll are data. The legacy question action event boundary stays intact. Removed the unreachable Local tab rendering. Strict window Clippy passed; no lint exceptions added.
- **Spec:** fixed the two native visual findings before the final capture: Set aside had inherited a Needs you chip, and a loading pull queue showed a false zero. Both failed first through real GPUI routes and passed after the fix. The first full gate exposed ten window test regressions. Compact detailed navigation, stable Go control placement, and the original question action boundary address the behavior regressions; the reopened-design test now exercises Confirm pick. The targeted rerun was green: 29 passed, 0 failed. No outstanding Critical or Important findings from the inspected paths.
- **Risk:** permission and persistence paths are unchanged. The same-checkout Go and step tests verify the selected checkout receives the write, the pull test pins the approved head, and the design test verifies preview selection cannot publish and confirmation records the selected option. These are executed GPUI/record checks. No system screen-reader or live-owner-data test was run.

## Try it

No preview unit, URL, database or browser recording: this is a native app. The `native_review_desk_pictures` test seeds its own scratch records and writes PNGs without a desktop window. From `~/dev/utils/reviewdesk`, set `DOCKET_REVIEW_DESK_SIDE=after` and `DOCKET_NEEDS_YOU_SHOTS` to a new output directory, then run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test --locked -p docket-window --lib native_review_desk_pictures`. Compare `1198-dark/design/after.png`, `658-light/design/after.png`, and the History and Set aside captures at each width. In the installed app, try switching from Questions to To read, returning from a narrow reader, and opening History without writing to any real item.

## Commits and gate

- `972b4d11` — separate Set aside from Open decisions.
- `2c1a8788` — build the Review desk and native readers.
- `090e5297` — merge the cached integration tip into the feature branch.
- `4bf4e8ba` — keep existing detailed controls stable and correct attention labels and counts.
- `381688bf` — move written design answers out of the pick footer and align secondary styling.
- `e9c76e57` — merge integration `5577bb76` after the repo requests menu landed.
- `f57bb01a` — extract the response button builder to satisfy the lint limit; no UI changes.

Gate command from `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.8 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Earlier gate `t5bv` passed on `4bf4e8ba`. The first publication follow-up gate (`t5c1`) stopped at Clippy’s function length limit; a strict lint rerun (`t5c2`) caught a redundant clone during extraction. Both issues were addressed in `f57bb01a`. Final gate `t5c4` exited 0 on clean HEAD `f57bb01a`; `gates.json` pins the full head and base `5577bb76`. `docket check`: valid, zero errors, 17 warnings. No push or pull request from this build.

```text
check_gate docket-1ph.8: ok
gates feat/docket-1ph.8-review-desk: ok
```

Publication follow-up terminals: `t5bx` red reproduction; `t5by` initial focused tests; `t5bz` green focused tests; `t5c0` before and initial after capture; `t5c1` initial follow-up gate; `t5c2` strict Clippy diagnosis; `t5c3` final After capture; `t5c4` passing final gate. The four inspected footer regions matched pixel-for-pixel in the exact-head recapture.

Earlier scratch terminals: `t5bn` baseline capture; `t5bm` initial feature capture; `t5bp` first gate (failed, `gate-fail-1.log`); `t5br` first regression pass (failed); `t5bs` strict Clippy and focused GPUI regressions (passed); `t5bt` baseline refresh and shared-output check; `t5bw` final native After capture from the workspace binary; `t5bv` final gate (passed). No scratch window or test-agent session was opened.

---

## Phase 1 picture checkpoint

The archived image links below are the first publication of this sheet set. The owner question uses the same art under `docket-1ph.8/` at `pr-assets` commit `6f422e85b261810fba195aa62b8349d869fe4f04`, named **Review desk as pictured**.

One pictured option: **Review desk mockup**. At 1198 dark, the queue stays beside the open item. At 658 light, the reader uses the full panel and the labeled back action restores the queue. The pictures use synthetic Cedar work and Docket’s palette; the Before pictures reconstruct `ee9052dd` from the current code. They are not native captures of Docket.

[Design pack](evidence/design-pack.md) · [Detailed picture notes, copy and rendered critique](evidence/review-desk.md)

## What to check in the pictures

| Change | State |
|---|---|
| `01-design-question` | Design question with pictures, paired comparison, an explicit pick and confirmation. |
| `02-other-questions` | Confirm question with Accept or a written alternative; reopened text question with original date and previous answer. |
| `03-owner-step` | Step with evidence, a copyable command, expected result and Done & send / Cannot do. |
| `04-pull-request` | Pull with checklist, head, comparison and Approve on Local. Send back is unavailable on the healthy fixture. |
| `05-work-approval` | Single Go approval, distinct from approving a pull request; bulk action stays in the queue. |
| `06-switch-queue` | Queue selector open; narrow queue after switching to To read; message open at both widths. |
| `07-history` | Answered questions and a separate Set aside list. The Before shows set-aside questions still appearing in Open. |
| `08-empty` | Combined All decisions queue with mixed work, then the empty desk with History available. |

Open sub-choice for the owner: whether the pictured full-width reader and back-to-queue behavior at 658 feels right. Only one narrow treatment is pictured; no split-width alternate is proposed. The picture keeps the existing Change answer operation and makes the reopened state explicit; it does not add an undo or change when reopening happens. No audited action is without a proposed home.

## Where the current actions go

| Current action | Review desk home |
|---|---|
| Open, kind filters, By kind / By age, open a row, Back to list | Queue selector (All decisions or a kind), sort in queue header, open item at right; narrow back restores the source queue and selection. Badge counts exclude Set aside from Open; To read counts unread separately. |
| Review questions; Accept a confirmation, Send answer, choose one or more, Send choices, Always give this answer where allowed | Questions reader. Keep the existing reply controls and guards; only the pictured design pick uses preview selection followed by Confirm pick. |
| Not now; Ask for more evidence; open ticket, linked pull or question evidence and return | Question reader. Not now files into History → Set aside; answer or request evidence there using the same reader. Keep ticket/linked-pull routes, evidence-pending/attached indicators, and go back to the question. |
| Review design, pick an option, open evidence; retry pictures; single/paired, before/after, prev/next, zoom/fit, open externally, close | Design or Pull reader opens the existing evidence viewer. Clear return path to the originating item, with its scope and draft unchanged. |
| Browse question history, search, filter answer kinds (including withdrawn), Change answer, Resend | History → Answered questions opens the existing search/filter list and receipts. Change answer takes you to the reopened question with its old answer and dates; Resend stays on eligible receipts. |
| Review steps; expand actions; copy/run instructions; open image, link or document; Add result, Done, Cannot do and Send reason, Resend or Clear a result | Your steps reader and existing step document/image reader. Finished/withdrawn steps in History → Other decisions; maintain existing expanded actions, result/delivery controls and return path. |
| Review pull requests, Refresh, open GitHub and check runs, expand checklist, local/remote evidence and retries | Pull requests queue and reader. Refresh is a queue tool; inspect one head, follow checks and evidence links, and use the comparison viewer without losing the originating row. |
| Approve on Local, Send back / Send again, Record in Docket, Review in Questions, see existing approval or refusal | Pull reader’s guarded action and receipt area; linked confirmation still opens Questions. Keep existing receipts from the pull queue (and via linked Go work), not a new store of archived PRs. Approve never merges. |
| Inspect new proposals, Show/Hide proposal, Approve a ticket/epic, Approve separately, Keep/Move to Backlog | Go approvals queue and selected proposal/work reader. Keep the existing rules for ready, inherited and new work. |
| Approve all ready, confirm/cancel; inspect approved, held, blocked or stuck work; open linked question, options, step or PR; Undo / Remove Go | Go approvals queue tools, and History → Other decisions links to the existing approved/held Go ledger. Keep action eligibility, grouped receipts, cross-links and Undo window. |
| Read or expand a message, open related ticket; Mark unread, Save, Dismiss, Move to inbox, Restore | To read reader; History → Saved and Dismissed open the same message reader with each folder’s existing actions and retention. |
| Results review: open note, comment, edit/cancel, Accept or Accept and next, Send back; view finished review | Keep the existing conditional Results destination and reader unchanged. It does not become an ordinary question or a generic Go approval. The Cedar fixture has no Results review. |
| Close/back from a ticket or document; project/machine scope; app navigation history | Existing reader and shell commands; return to the same desk location. Far/watched tabs, Board, List, Graph, Timeline, Backlog and the shell footer are unchanged. |

## Evidence and review

- **Verified:** the two SVG artboards per state were rendered in private headless Sway at 1×. `capture.py` compared the compositor pixels to the source raster for all 16 files. `python3 .pi/review-desk-r3/verify.py` passed: 16 distinct PNGs, eight pairs, expected sheet dimensions, no extras. All 16 files in the published `pr-assets` commit matched the checked local sheets byte for byte. The headless compositor and image viewer exited; no preview or test-agent terminals were started.
- **Standards:** the pinned-base diff is empty; the code-review diff gate has no product change to review. SVG/capture helpers live under ignored `.pi/`. `docket check` reported `valid: true`, no errors, and existing work-branch, unpublished-record and epic warnings. No ticket/status changes or commits. Visual review fixed cramped step text, ambiguous bulk-action labeling, a receipt that looked editable and a baseline PR caption overlapping its action.
- **Spec:** the PNGs cover all requested readers, switching, History and empty, at both widths. Actual current code was used to audit the paths and baseline, but the mockups do not verify keyboard focus, drafts and scroll restoration, write refusals, retries, receipts, real images or count behavior in the native app.
- **Risk:** no persistence, policy, wire, public API or concurrency diff; native interaction risk remains unverified. No product gate in Phase 1. This finding applies to the Phase 1 mockups only; Phase 2 evidence is above.
- **Branch HEAD:** `ee9052ddaa91e9a4fefb92d3f67f156688522182` on `feat/docket-1ph.8-review-desk`.

## Published pictures

Local folder: `~/dev/utils/reviewdesk/.pi/design/docket-1ph.8`. Published folder: `docket-1ph.8-desk`. Map the one **Review desk mockup** option to the eight change keys above. For each key, Before first and no unlabeled alternatives.

Image: https://github.com/rpmessner/docket/blob/de7adf820e6b1812bbc09caaa191ffd9c7f91215/docket-1ph.8-desk/01-design-question/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de7adf820e6b1812bbc09caaa191ffd9c7f91215/docket-1ph.8-desk/01-design-question/review-desk.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de7adf820e6b1812bbc09caaa191ffd9c7f91215/docket-1ph.8-desk/02-other-questions/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de7adf820e6b1812bbc09caaa191ffd9c7f91215/docket-1ph.8-desk/02-other-questions/review-desk.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de7adf820e6b1812bbc09caaa191ffd9c7f91215/docket-1ph.8-desk/03-owner-step/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de7adf820e6b1812bbc09caaa191ffd9c7f91215/docket-1ph.8-desk/03-owner-step/review-desk.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de7adf820e6b1812bbc09caaa191ffd9c7f91215/docket-1ph.8-desk/04-pull-request/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de7adf820e6b1812bbc09caaa191ffd9c7f91215/docket-1ph.8-desk/04-pull-request/review-desk.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de7adf820e6b1812bbc09caaa191ffd9c7f91215/docket-1ph.8-desk/05-work-approval/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de7adf820e6b1812bbc09caaa191ffd9c7f91215/docket-1ph.8-desk/05-work-approval/review-desk.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de7adf820e6b1812bbc09caaa191ffd9c7f91215/docket-1ph.8-desk/06-switch-queue/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de7adf820e6b1812bbc09caaa191ffd9c7f91215/docket-1ph.8-desk/06-switch-queue/review-desk.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de7adf820e6b1812bbc09caaa191ffd9c7f91215/docket-1ph.8-desk/07-history/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de7adf820e6b1812bbc09caaa191ffd9c7f91215/docket-1ph.8-desk/07-history/review-desk.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de7adf820e6b1812bbc09caaa191ffd9c7f91215/docket-1ph.8-desk/08-empty/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/de7adf820e6b1812bbc09caaa191ffd9c7f91215/docket-1ph.8-desk/08-empty/review-desk.png?raw=true

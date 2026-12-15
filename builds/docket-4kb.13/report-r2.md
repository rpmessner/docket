# docket-4kb.13 · Progress

Local Decisions → Pull requests and the expanded card now keep Send back and Approve in place. A busy Rail primary or secondary button changes its label, blocks pointer input, leaves keyboard navigation and moves a line along its bottom edge. Reduced motion keeps the line still. The reason has a reserved 18px line even when empty. No change to the checklist, approval authority, record format or Undo availability.

Branch `feat/docket-4kb.13-busy-buttons`, clean. Merged `origin/feat/docket-dnc.37.3-split-desk` (PR 235, panels, then PR 236, Work approvals ledger) without conflicts.

- c1c536be3731f7aa796a48af3a03e1db581a5743 — Rail busy face and motion
- 99b9f5298804e1bad6f4d01157b3bd98b2d44735 — local action row, fixtures and tests

- 53f7bf2325b48ab3252d0e64350bf71204194d85 — merge panels and reverify

## Evidence

Captured: 2fd6f308348f421de606d9f0131b70f93299d91e → 820777e1c94b948be9ca980cab8472e631edafb9

820777e merges the ledger. All four new full-resolution captures matched the corrected panels captures byte-for-byte.

39167f8 fixes the fixture only. The live divider was not focused. The direct snapshot skipped the `server.rs:22` guard that prevents Board focus setup in the new window (`graph/batch.rs:111–116`). With the guard, both 1198 captures show the dark well (#101019 at 575,350). Pixel differences from the prior captures are confined to the divider and its shadow. Both 658 captures are unchanged. F6 or clicking the divider produces the real focus ring.

Retook all four whole-window GPUI captures at 2× and reduced to logical size. Before used an archive of the integration tip with only test fixture changes; after used the merged worktree. Same synthetic #7, five independent states: checking, ready, saving, approved, conflict.

- `builds/docket-4kb.13/evidence/pull-states-658/{before,after}.png`
- `builds/docket-4kb.13/evidence/pull-states-1198/{before,after}.png`

Differences from Progress: Checking… and Saving… replace Checking design… and Saving approval…; the full explanation remains below. Other busy labels are Loading… for required pictures and Sending… for saving or delivering a fix request. The kit uses medium button type and a 5px icon gap rather than 6px. The moving edge is 44% of the inner width, about 69px rather than 68px, centred in the capture. Matching the 22.5px checking line to the 26px disclosure removes half a pixel of mockup spacing; slight raster and text-weight differences. Both widths now have the inset top bar, framed panes and inset footer from PR 235. The buttons sit 7px farther left and about 13px lower than the pick. At 1198 the divider is dark and the base already shows an Active epics table with ticket numbers and counts instead of the pick’s two-column tiles; visible both before and after. No other visible differences found.

UX critique: composition and affordance pass at both widths. Only the ready Approve is filled blue; blocked Send back is outlined, inactive controls are muted, and the approved receipt has a check. Typography: fixed the mockup’s cramped busy labels. No brand files. Narrow reasons may ellipsize within their own line.

## Review against 3bc6d6b97ec2b226d39d84adce152c8cbb89ff7c, rechecked against 2fd6f308348f421de606d9f0131b70f93299d91e

- Standards: fixed Clippy findings and a host literal in `pulls/tests/buttons.rs` flagged by forge_boundary. The fixture now derives keys from SAMPLE. Existing decision and picture machines remain authoritative. No protected config edits.
- Spec: fixed a measured 0.5px checking → ready shift. Three navigation tests clicked the centre of a card, now sometimes a disabled button; they click the title instead with the same assertions. `input_tests/pull_buttons.rs` covers 20 local cases at 658, 1198 and a 1000 window clamped to the minimum split, 160-character title and docket-dnc.37.17. Checks slot sizes, positions relative to the footer, ticket separation, label widths, reason height, click/Enter refusal and unchanged approval state. Checking → ready → saving → approved also checks absolute Y. Checklist contents can still change the height above the row. The motion test advances GPUI’s clock 400ms for both button kinds and checks the reduced-motion alternative. First read and remote have separate assertions. No open Critical or Important findings in the agreed scope.
- Risk: no persistence, wire, public API, shared config, worker or concurrency changes. The same approval and send-back handlers are attached only when available. Existing tests cover actual recording, retries and delivery. No owner desktop interaction, scratch terminals or child sessions.

## Not converted

As agreed with t1fx, a first read with no pull yet shows Refreshing… and no card. Cached rows remain on refresh. Ordinary screenshot loading stays in the header; it does not gate approval. An incompatible confirmation still routes to Review in Questions.

For docket-vbl: the remote card shows Approved, Not approved or Approval unknown on the named machine, never a local Approve button. An eligible fresh card offers Send back for a fix or Retry notice. During submission the action is replaced by `Sent`; Unknown shows `Sent, not confirmed`; matching Retryable shows `Sent, not confirmed` plus `Send again` when fresh and eligible. Retiring shows `Sent, not confirmed · Checking the previous request…`. Confirmed shows `Confirmed · <time>` with no suffix or ` · Notice delivered`, ` · Notice not delivered`, ` · Notice delivery unknown`. Changed shows `Pull changed. Review it again before sending.`; refusal shows `Refused · <reason>`. Saved send-back status is separate: `Sent back · ` then No coordinator, Notice not delivered, Notice delivery unknown or Coordinator notified. `Loading image…` replaces that image’s load control and hides the other image actions while loading, independently of send-back.

## Not verified / remaining

No live forge, actual owner approval, desktop or browser trial. Static evidence cannot show the moving line; the clock test exercises it.

## Verification

After both integration merges, `pull_buttons`, `decision_card_titles` and `rail_measure_cards` passed (6 tests). PR 235 now reserves space for the title ellipsis; the title measurement includes 160-character cases at the minimum split, 658 and 1198. Reviewed both new image pairs; all five button rows and reasons fit.

Final `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exit 0 (`/tmp/dkb13-ledger-gate.log`):

```text
test result: ok. 513 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 187.99s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (891 tests, 0 expectations)
Ran 10 tests in 0.382s
OK
```

`git diff 2fd6f30...HEAD --check` clean. Main checkout `docket check` valid, no errors, unrelated claimed-ticket warnings. No push, PR or ticket close.

## Try it

Open either after.png above to compare the five states without recording an approval. To regenerate in this worktree:

```sh
out=$(mktemp -d)
DOCKET_PULL_SHOTS="$out" CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 cargo test -p docket-window --lib --locked pull_buttons
printf '%s\n' "$out"/*.png
```

After coordinator install, open Decisions → Pull requests. On a marked pull, watch Checking… turn into Approve on Local without moving. A conflict should enable only Send back. Only approve a real head you intend to approve: Saving… should become the green receipt with no Undo. With reduced motion the gold line stays still. Native GPUI, no browser checks: preview unit/owner/URL, database seed, walkthrough JSON, recording and video are not applicable.

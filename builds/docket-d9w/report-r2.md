# docket-d9w: Needs you

Commit `a54f502bd573df6fcb59d9b1fffb404f1ce43554` on `feat/docket-d9w-needs-you`. The worktree is clean. Nothing was pushed or merged.

## What changed

Needs you replaces the six local decision tabs. Open shows pull requests, questions, steps, and Go approvals in that order, with mail in To read. By age orders decisions together and still keeps mail separate. Done includes answered questions, finished steps, and approved or held work. Saved and Dismissed contain mail. The badge counts waiting decisions and uses a separate dot for unread mail. Results, remote and watched desks, the ticket pane, and the real Shell header and footer stay in place.

Selecting a row replaces the ledger with its reader. Back to list restores the filter and scroll position. The kind filters also lead to the existing review controls for bulk Go, special question and PR states, completed-step details, and searchable question history. The approved information architecture note is in `notes/2026-12-18-decision-needs-you-tab-ia.md`.

The cached integration tip matched the brief's base at closeout. I did not see `docket-xg4.27`, `docket-3gh`, or `docket-2tn` on that tip, so this branch does not include their later changes.

## Pictures

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc a54f502bd573df6fcb59d9b1fffb404f1ce43554

`evidence/manifest.json` lists [compact light](evidence/compare/compact-light/after.png), [Done dark](evidence/compare/done-dark/after.png), and [wide dark](evidence/compare/wide-dark/after.png). Each key has a `before.png` and `after.png`. Before uses the integration tip's native Shell with the same test fixture. After uses the commit above. The logical window sizes are 880 × 756 and 1198 × 786. The PNGs are captured at 2× scale.

The live decision pane is narrower than the approved pictures, which gave the ledger the full window. The split is unchanged. The toolbar wraps and the wide rows can use two lines for a title or status. Compact rows tuck project and date beneath the title. All seven decisions are above the fold in both Open captures. The compact capture shows the unread mail and a scroll cue for the last read message. Done shows the pictured In hand, Stuck, and Waiting on you states without raising the badge.

## Verification

- The three rendered-state tests failed on the pinned tip because Needs you did not exist. The failing test run `t3wc` also wrote the three Before images.
- The eight new rendered tests passed on the build. They cover the pictured states, age order, returning to a filtered list, current-head PR approval, and Go and step writes scoped to the selected checkout in All projects. The updated mail tests cover the unread indicator, save, dismiss, restore, undo, keyboard return, and reader scrolling.
- The full Rust gate, the diff check, and the final capture tests all exited 0 at `a54f502bd573df6fcb59d9b1fffb404f1ce43554`. `docket check` in the main checkout returned `valid: true` with no errors and its existing warnings.

`closeout.py` output:

```text
check_gate docket-d9w: ok
gates feat/docket-d9w-needs-you: ok
```

From `~/dev/utils/docket`, I recorded these gate commands in this order with `timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-d9w` and one `--gate` per command. The receipt is `builds/docket-d9w/gates.json`.

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh
git diff --check 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc...HEAD
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 DOCKET_NEEDS_YOU_SHOTS=~/dev/utils/docket/builds/docket-d9w/evidence/compare /usr/sbin/mise exec -- cargo test --locked -p docket-window input_tests::needs_you
```

## Review notes

- **Standards.** No critical or important findings remain. `view/needs_you.rs:11` declares every ledger and reader transition. Collection and sorting live in `view/needs_you/rows.rs`. The kind actions reuse the existing renderers and handlers. No lint exemptions were added. At a wide split, the initial review button landed under the next view's bulk Go hover preview. Moving the button right stopped the row movement. The native disclosure regression now passes.
- **Spec.** The three pictured states use the real split Shell. Results is the only other local decision tab. The rewired window tests use visible filters and review controls. No legacy action test was dropped. The `9+` display convention remains above nine decisions. The backing CLI routes are unchanged.
- **Risk.** Readers carry the checkout path and item ID. Existing handlers still write the records. `input_tests/needs_you.rs:220` tests two projects with the same ticket ID and confirms that only the selected repository gains Go. The step test checks both repositories' records, and the PR test verifies a receipt for the displayed head. These are native window tests against scratch stores. They do not exercise a live GitHub or remote session.
- **Visual.** The number and unread dot remain distinct. Section headings and icons keep the groups identifiable without color. The narrower live pane needs more line wrapping than the mockups, but the final crops keep the titles and Done statuses readable. The reader has Back to list and the focused row works with Enter on return. I did not check forced colors or the macOS Dock badge.

The old Work approvals wording outside the tab, including the stalled tooltip and Backlog help, stays unchanged under the approved scope. Reconcile the three neighboring changes if they land before integration. No browser check applies.

## Try it

Open the native Docket window once the coordinator launches this branch. Choose **Local**, then **Needs you**. Switch between **By kind** and **By age**, open a row, and use **Back to list**. Choose **Done** to see outcomes without changing the badge. Switch the project picker between one project and **All projects** to compare the counts. Use the pictures above to check the live split at both widths.

There is no preview unit, URL, database, browser walkthrough, or recording. The captures use the test's scratch repositories. No scratch window remains open.

No test agents ran. The coordinator can retire the exited command terminals `t3t2`, `t3t7`, `t3tg`, `t3tj`, `t3tr`, `t3v5`, `t3v9`, `t3vc`, `t3vs`, `t3vz`, `t3w0`, `t3w5`, `t3w8`, `t3wc`, `t3wm`, `t3wn`, `t3wv`, `t3wx`, `t3wy`, and `t3wz`.

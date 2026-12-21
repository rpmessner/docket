# docket-krs: Resend notice

## Summary

Tickets: docket-krs

Design: docket-krs docket-q-c82ee7f1829b9a85 f9f97ab0d50415a09565bfe3ffebfb988f5bc7b82ec6b7d485d1f54ad5f2d778 Resend notice

Visual change: docket-krs/pr-card-wide-dark: The approved card shows the capped notice and Resend notice under its status.
Visual change: docket-krs/pr-card-narrow-light: The same warning and control fit side by side at narrow width.

When automatic delivery reaches the existing cap, the card shows **Approval notice not confirmed** without removing **Approved on Local**. **Resend notice** makes one attempt for the current approved head. Refusal or an uncertain result leaves the warning and lets you try again. Confirmation clears the capped record and restores the usual delivery receipt. The resend does not write another approval, reset the retry budget, or change the notice wording or route.

## Evidence

Captured: 40833877aa09603d4933ec455ff2bb578aa23583 bced063bfcf966b306dc64539d5a5e8d904f341b

- [Native captures and restored states](evidence/manifest.json): 1198×720 dark and 658×720 light, in private headless Sway, using made-up PR #7. Before is a delivered approval on the integration tip. After starts with the same approval's capped record on the feature head. Clicking Resend notice sent exactly one paste, left the approval receipt byte-for-byte unchanged, and restored the original card with **0 differing pixels** at both widths. The existing Needs you navigation and action insets match the integration baseline, not the older mockup chrome.
- Failing-first: `cargo test --locked -p docket-window capped_approval_resends_only_its_notice` saw the expected four attempts but failed at `s.visible(WARNING)`. `cargo test --locked -p docket-window approval_retry` then passed all three focused tests. They cover automatic recovery when reachable, the capped card, failed resend without rearming automatic retries, a held send lock, one confirmed resend without republishing approval, and a new live head before the card refreshes.
- `docket check` in the ticket checkout: valid, no errors, 13 existing tracker warnings.

## Final gate

From the main checkout:

```sh
cd ~/dev/utils/docket
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-krs --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Command list recorded in [gates.json](gates.json): `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. Exit 0 at `bced063bfcf966b306dc64539d5a5e8d904f341b`; output: `check_gate docket-krs: ok`, `gates feat/docket-krs-resend-notice: ok`. The gate covers formatting, Clippy with warnings denied, workspace tests, Cargo Deny, lint floor, text guards, and Python tests.

## Review notes

Reviewed against brief base `e13c246c978a0b66b9be9b1e702f17956dfa0367`. The feature-only review range after the integration merge was `40833877...bced063b`.

- **Standards:** Fixed the missing explicit resend state machine and moved capped-notice observation out of the already-long ready dispatch loop after the first full Clippy gate caught it. Final gate is clean. No open findings.
- **Spec:** The rendered row matches the picked copy, placement, and control in both layouts. The restored card matches the original under both themes. The stale-head test verifies no paste for the previous head. Existing retry timing, cap, routing, notice text, and approval authority are unchanged. No open findings.
- **Risk:** The worker rechecks the live head, the saved approval, and the exact capped record. A per-pull attempt lock protects the final automatic attempt and manual resend across current-version windows; it does not hold the notice-book lock across I/O. The focused held-lock test observed no paste under contention, and the native flow observed one paste and an unchanged approval receipt after release. No notice-book or wire schema change. An earlier paste may have arrived without confirmation, so an explicit resend can still produce a duplicate notice. Live GitHub/Herdr delivery, mixed-version concurrent windows, and keyboard-only interaction were not exercised; native checks used fake GitHub and Herdr replies.

## Commits and remaining work

`9e4b21ed` implements Resend notice, `2a372622` moves capped observation out of the ready loop, and `bced063b` merges the current integration tip. No known work remains in this build. Nothing pushed; ticket status untouched. No test-agent sessions were started. The capture windows and private Sway processes exited; final command terminals `t4pt`, `t4pw`, and `t4ps` have exited.

## Try it

This is a native window; no browser preview unit, URL, database, walkthrough JSON, or video was requested. To replay the same two scenarios while the worktree is available:

```sh
cd ~/dev/utils/docket-krs
python3 .pi/krs/capture.py before /tmp/docket-krs-baseline-40833877 /tmp/krs-try --click .pi/krs/click
python3 .pi/krs/capture.py after /tmp/docket-krs-after-bced063b /tmp/krs-try --click .pi/krs/click
```

The script seeds its own temporary Git repos and starts and closes private headless Sway. Compare `before.png`, `after.png`, and `after-restored.png` in either `/tmp/krs-try/pr-card-*` folder. You should see the warning and Resend notice only in `after.png`; the approval stays green in all three.

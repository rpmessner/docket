## Summary

Tickets: docket-krs
Design: docket-krs docket-q-c82ee7f1829b9a85 f9f97ab0d50415a09565bfe3ffebfb988f5bc7b82ec6b7d485d1f54ad5f2d778 Resend notice
Visual change: docket-krs/pr-card-wide-dark: an approved card whose notice hit the retry cap shows "Approval notice not confirmed" and a Resend notice button under its status, keeping "Approved on Local" (1198, dark).
Visual change: docket-krs/pr-card-narrow-light: the same warning and button side by side at 658, light.

```text
approval notice: automatic retries reach the existing cap
  card keeps "Approved on Local"
  + "Approval notice not confirmed"   [Resend notice]
on Resend notice (live head still the approved head)
  one attempt; no new approval, retry budget untouched, same wording and route
  confirmed            -> capped record cleared, usual delivery receipt back
  refused / uncertain  -> warning stays; try again
```

Before each attempt, the resend rechecks the live head, the saved approval and the exact capped record. A per-pull lock keeps the final automatic attempt and a manual resend from both sending.

## Evidence

Made-up data (pull request #7), native window in headless Sway, fake GitHub and Herdr replies.

Captured: ebe4d3b20402744dcef79e12fafaed24ce04b3e9 b080742479ca206c4063617899a592ea945512e9

- **Before:** `capped_approval_resends_only_its_notice` saw the four automatic attempts, then failed: no warning was visible.
- **After:** the three `approval_retry` tests pass: recovery when reachable, the capped card, a failed resend that doesn't rearm automatic retries, a held send lock, one confirmed resend that doesn't republish the approval, and a new head arriving before the card refreshes. In the native run, one click sent exactly one paste, left the approval receipt byte-for-byte unchanged, and restored the original card with 0 differing pixels at both widths.
- Gate (`scripts/gate.sh` with a scratch HOME, `XDG_RUNTIME_DIR` and `HC_SOCKET` and no real `hc` on PATH, while docket-nwi.31 is open) exit 0 at e8c7b1fc after merging integration 5ee53984; it has since merged ebe4d3b2 with no conflicts at b0807424, and publish reruns the gate there. Two conflicts in `pulls/view.rs` and `view/actions.rs` kept both sides: the Release guard, Approved on Local marker and carried-approval note from integration, and the capped-notice row and receipt handling from this change.
- **Not verified:** live GitHub and Herdr delivery, two windows of different versions at once, keyboard-only use. If an earlier paste arrived unconfirmed, a resend can still deliver the notice twice.

## Merge Danger

**Door:** two-way

**Blast Radius:** approval-notice

Only the capped-notice case of an approved card; no notice-book or wire format change.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

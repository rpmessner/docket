## Summary

Tickets: docket-vbl
Design: docket-vbl docket-q-474c0375bcb43510 f0a590a1d2ccd589b469ccd424c76442acda6819f5a9dc8fb93d9af330827b26 Destination
Visual change: docket-vbl/setup-1198: before pairing, Approve on desktop is disabled with "Pair both windows to approve here. You can still approve on desktop."
Visual change: docket-vbl/ready-1198: paired, the card shows Approve on desktop with a muted "Paired with desktop" note.
Visual change: docket-vbl/busy-1198: while signing, the button keeps its width and reads Approving…, then Checking….
Also captured: unknown-1198 (when the destination can't be reached, an amber note under the button says why.), and ready and receipt at 658.
Visual change: docket-vbl/stale-1198: an old pairing shows an amber note to pair again.
Visual change: docket-vbl/expired-1198: an expired request disables the button with "Request expired. Refresh and approve again."
Visual change: docket-vbl/unpaired-1198: a revoked pairing reads "Pairing ended. Pair both windows again or approve on desktop."
Visual change: docket-vbl/receipt-1198: after approval the header says Approved on desktop and a receipt line names the approving machine, head and time.

Signed far approval (owner answers docket-q-c8de38372ce1b5c7 and the Destination card, docket-q-474c0375bcb43510). One window can approve a pull request that another machine records, for any one-way pair of approving window and recording machine; the first real pair is my_mac to desktop.

```text
approving window (my_mac)            recording machine (desktop)
  Approve on desktop
    sign approval for pull + head  ->  verify signature, pairing epoch, head
                                       write a v2 owner receipt
  Approved on desktop              <-  receipt
merge guards read docket pull show: v1 and v2 receipts give the same verdict shape
```

Fail-closed by default: until both hosts pass the OS confinement and non-exportable hardware key checks, every window shows Setup, and `docket pull pair` refuses. `docket pull unpair` and the pairing file are owner-only paths in `docket guard paths`.

## Evidence

Captured: 67668606b50646939b06fc6cc4eb2d8d0122e616 13baaa5c87aacc9f4e3bff69edf0bc8c35e5273b

Made-up data: a `desktop` machine with project docket, PR #42 (`a41bc27`, `src/selection.rs +18 −4`), approving from `my_mac`. 658 and 1198, dark. The "Image unavailable" box is the fixture's PR body image, not part of this change.

- `verify-merge.py` against the dotfiles hooks and the pi guard: 15 receipt cases, 0 mismatches; Python, shell and Pi all switched; 441 file sets and 137 command checks, 0 discrepancies. New cases: `version=3` gives `unsupported_version`, a v2 receipt missing fields gives `malformed`.
- The dotfiles guards read the verdict, not receipt files, so they accept v2 receipts unchanged; the shell and edit guards block writes to the pairing file and `docket pull unpair` (checked against the built binary in a scratch home).
- Full gate recorded with closeout at the head.

**Not verified:** a live two-machine trial; it needs the hardware key checks (follow-up).

## Merge Danger

**Door:** two-way

**Blast Radius:** merge approval

Adds a v2 receipt format alongside v1 and the readers for both. Signed approval stays off until both hosts pass the hardware checks, so today's approvals behave as before. Follow-ups: hardware key providers and the checks that turn it on, in-window pairing, and the dotfiles guard fallback list and v2 test cases.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

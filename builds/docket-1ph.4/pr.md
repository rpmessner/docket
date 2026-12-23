## Summary

Tickets: docket-1ph.4
Design: docket-1ph.4 docket-q-97cc477d9f3e4d5b b6e42ae0d526ac02188d7a667fa1e5493bd5121d3781822334e941cd17037780 Full-screen detail
Visual change: docket-1ph.4/queue: new `docket inbox` queue at 40 columns, grouped into Questions, Your steps and Pull requests.
Visual change: docket-1ph.4/queue-wide: the same queue at 60 columns.
Visual change: docket-1ph.4/partial: a partial read keeps confirmed rows and says which group couldn't be read.
Visual change: docket-1ph.4/pr-detail: a pull request opened full screen, with its URL, full head and review reference.
Visual change: docket-1ph.4/owner-refusal: an ordinary item explains that owner access is needed to act.
Visual change: docket-1ph.4/desktop-handoff: a pictured design question hands off to Docket on desktop.
Visual change: docket-1ph.4/shared-states: loading, nothing waiting, total failure, and partial with nothing confirmed.

`docket inbox` shows what needs you in a terminal, sized for a phone in Herdr. It only reads.

```text
docket inbox
  queue: Questions / Your steps / Pull requests   (↑↓ select, Enter open, r refresh)
  Enter -> item full screen                        (Esc back to the same row)
    question with pictures -> "Review in Docket on desktop"
    other items            -> "Owner access required. Open Docket on desktop to act."
  refresh: keeps confirmed rows on a partial read; drops a detail that changed
  status to Herdr: OSC 7501, sent only when it changes (blocked / idle)
```

It reads the existing local stores and pull policy; the desktop window, Herdr, owner records and merge rules are unchanged.

## Try it

From `~/dev/utils/phoneinbox`, run `python3 -B .pi/try-inbox.py --40` in a terminal (or a Herdr terminal to try it on the phone). It uses made-up records and no live GitHub reads. You should see four rows. Arrow down once and press Enter: only the pictured question shows, with "Review in Docket on desktop". Esc keeps that question highlighted. Open the step for "Owner access required", or the PR for its full head. `r` refreshes, Ctrl+C exits.

## Evidence

Captured: 679b574191c8939b34a607dca786712578865c73 e11b597d77cfc7ae5a4e16eee76a46ddd7c45d8a

Terminal captures in Foot on headless Sway with made-up records, at 40×36 dark and 60×36 light. New screen, so no before.

- Six PTY scenarios pass: queue and detail at 40 and 60 columns, Esc keeping the selected item, approved versus unreadable PR receipts, stale detail and partial-to-complete status, a pasted line plus Enter that doesn't navigate or change any record, and scrolling a 13-row Unicode detail.
- In a real Herdr terminal on the final binary: opened the design question at 40 columns, detached, reattached at 60, and Esc returned to the same row; `hc get` showed the inbox go from blocked to idle after its periodic read.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 0777e384 on base b6c30477.

## Merge Danger

**Door:** two-way

**Blast Radius:** new command

Read-only. Anyone who can see that terminal sees the records, so run it only where viewers already have read access.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

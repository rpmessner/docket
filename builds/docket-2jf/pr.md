## Summary

Tickets: docket-2jf
Design: docket-2jf docket-q-224e0692db2569a5 e5b4c5b573eea3f99b2ddc2224bf9100aa7fe2d493df477134bd9764027819c4 Tinted callout
Visual change: docket-2jf/narrow: at 658 wide, Work approvals shows who acts next for a design ticket in a tinted callout; Open question takes you to the pending design question without answering it.
Visual change: docket-2jf/wide: at 1198 wide, the right pane shows the same callouts for missing mockups and a pending choice.

Design approval slice 3: a ticket marked as a design change is not handed to a build until you have picked a pictured option, and docket says so instead of leaving it looking stalled.

```text
a design ticket with your Go but no current pick
  docket ready                 leaves it out, and prints "Not ready: ID needs design approval (reason)"
  docket ready --go --json     "pickup":"needs_design", "why": missing | incomplete | pending | not_approved
  next to launch, ready wakes  skips it; the next ordinary ticket is offered instead
  capacity                     counted under excluded.needs_design
  Work approvals               red callout "No options yet. The coordinator needs to send mockups."
                               orange callout "Waiting for your choice." with Open question
after your pick                dispatched like any other ticket, one wake
unmarked tickets, the Board's stopped-build cards, stalled statuses     unchanged
```

**Merge the Herdr look (182) first.** The callout uses its pill and colour helpers, so this branch contains it; until 182 is merged this pull request's diff shows both.

## Try it

After 182 and this are installed: any design ticket you have given Go to shows one of the two callouts on Work approvals. Click Open question on an orange one; it should land on that design question without answering it.

## Evidence

Captured: a5a5a36 e765cb241d3c88501d5f253831b27bb976b7f7e7 (offscreen renders on the Herdr look, made-up data).

| Change | Before | After |
| --- | --- | --- |
| docket-2jf/narrow | ![before](https://github.com/rpmessner/docket/blob/f074e2b39c3cc8cb269366822fbc926240d4634d/docket-2jf/narrow/narrow-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/f074e2b39c3cc8cb269366822fbc926240d4634d/docket-2jf/narrow/narrow-after.png?raw=true) |
| docket-2jf/wide | ![before](https://github.com/rpmessner/docket/blob/f074e2b39c3cc8cb269366822fbc926240d4634d/docket-2jf/wide/wide-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/f074e2b39c3cc8cb269366822fbc926240d4634d/docket-2jf/wide/wide-after.png?raw=true) |

- One test per row of the spec's dispatch table; command-line tests in scratch repos cover Go inherited from an epic, a pick made from a linked checkout, the last free slot, set aside, written answers, Neither, reopen, a replaced proposal, a withdrawn one and corrupt history.
- Window tests: no wake while blocked, exactly one after the pick, both Work approvals rows, and the Board card text unchanged.
- `scripts/gate.sh` exits 0 at this head.

**Not verified / limits:**
- A design question you answered with Not now still reads as stalled, as every question kind does today. Whether that should change is a follow-up for all kinds.
- The skills scripts need to accept the new status (their ticket sk-mt0). I will not install this until they say it is merged.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

Changes which approved tickets coordinators in every repo are offered. A design ticket with a plain, older answer stops being offered until it has a pick on the design card.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

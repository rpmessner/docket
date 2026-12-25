---
id: docket-nwi.53
title: "Slots: a coordinator can withdraw a finishing slot ask it no longer needs"
type: feature
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-23
closed: 2026-12-24
close_reason: "merged #595 as a503aee42cc4238e33f8aa4fe3b5b7196c7cada9"
stage: "end"
---

## For you
A coordinator can take back a finishing slot ask it no longer needs, so a stale ask stops being granted and holding a slot that other work could use.

## Why now
Skills coordinator t5c8, 2026-12-23: `closeout.py tip-merge` asked a `fix_round` slot for sk-xr6.78 (PR 343). The coordinator then resolved the conflict by hand and republished, so the round was never needed. Docket has since granted that ask twice (latest due 12:56) and will keep re-granting it. `docket slot` has `ask`, `redeem`, `launch-failed` and `release`, but nothing to withdraw an ask or decline a grant that was never redeemed. Each grant holds a finishing slot until it lapses.

## Touches
`docket slot` (a `withdraw TICKET JOB` subcommand, or equivalent), the slot journal and ranker in `crates/docket-core/src/slots/`, and the coordinator docs that name the slot commands. Optionally, drop a finishing ask on its own when the ticket's PR head moves after the ask.

## Leaves alone
Grant expiry, redemption and collision admission; asks that are still wanted.

## How to check
- A CLI test: ask a `fix_round` slot, withdraw it; no grant is issued and the queue no longer lists it. Withdrawing a live unredeemed grant frees its slot for the next job.
- Withdrawing a redeemed grant is refused (use `launch-failed` or `release`).
- Run `verify-slots` and `verify-collisions`: the bound holds with withdrawals.

## Risk or cost
Small to moderate: a new journal event that replay must handle across old and new readers.

## Visual change
No

## Notes
- 2026-12-24 user: 2026-12-24 coordinator t5cg: second report, from the Mac checks session: a coordinator asked 'docket slot ask <id> resume' for a design round by mistake (build stopped, clean worktree). Docket keeps granting it after hold, release and each 10-minute lapse; 'docket slot release' refuses (no --self slot), and the launcher refuses the grant for a design round ('cannot resume pickup granted'), so the ticket can't restart. Also wanted here: 'docket slot ask' refuses a design round, since its own help says design rounds join by themselves. The same stuck step_up grant blocks docket-ys4 today.
- 2026-12-24 user: 2026-12-24 coordinator t5cg: third case, again from the Mac checks session (unreproduced): after 'docket slot ask <id> after_pick', docket regrants after each lapse while the launcher wants a 'new' slot, so the ticket can't queue as a new start. withdraw must cover waiting and granted after_pick asks too, so the ticket can then ask as new. This one blocks a build now.

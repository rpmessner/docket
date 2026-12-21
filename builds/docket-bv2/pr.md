## Summary

Tickets: docket-bv2
Design: None: nothing a user sees changes.

`docket pull check-body` now applies the window's picture limit. #367's body passed check-body, but its last four required pictures sat at positions 17-20, past the window's 16-picture viewer, so the owner's card could not verify the design evidence and turned off Approve and Send back.

```text
docket_core::evidence
  PICTURE_LIMIT = 16                     (window: images::COUNT = PICTURE_LIMIT)
  picture_order(urls, source)            source filter + dedupe, body order
docket_core::forge::endpoint             moved from docket-window so both count the same pictures
check_body
  for each required Before/After beyond PICTURE_LIMIT
    gap "<ticket>/<change>: beyond the window's first 16, picture N <Before|After>"
```

## Evidence

- `pictures_past_the_window_limit_are_named`: six extra pictures before a seven-change Evidence table give exactly four gaps (pictures 17-20, Before and After of the last two changes), and `check` agrees. Fails before the fix.
- #367's real body: today's order is complete; the old order, with the six "Not pictured" captures moved back above the Evidence table, names `docket-2ht.7/waiting-hook-1198-dark` Before (17) and After (18), and `docket-2ht.7/waiting-reconnect-658-dark` Before (19) and After (20).
- `cargo test -p docket-core` passes; window `pulls::` tests 51/51.
- Not covered: pictures inside block quotes. Core now counts them; the window's markdown parser was not tested against them.
- Full gate recorded with closeout at the head.

## Merge Danger

**Door:** two-way

**Blast Radius:** check-body

A body with more than 16 pictures can now fail check-body where it passed before; that is the point. New public items in docket-core: `evidence::{PICTURE_LIMIT, picture_order}` and `forge::endpoint`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

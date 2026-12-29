# Review

## Round 1 (2026-12-23, coordinator t5cg)
Accepted. Read the diff: `retired()` reuses the existing retire test in `LoopRecord`; `retired_builds` only adds open tickets with no terminal whose last stage move is a retire, so closed tickets and re-launched builds are unchanged. Cost: one loop read per open ticket per ranking; acceptable at current ticket counts, worth watching. Not covered here: docket-c9s.6 stopped mid-retire (tip line, no end move); that is a coordinator retire to finish, not this bug.

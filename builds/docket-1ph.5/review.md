# Review

## Round 1 (2026-12-24, coordinator t5cg)
Accepted. Writes go through owner_ops behind the boundary check (checked at prepare and send), table FSM, separate review/send, stale-record and undelivered-notice cases tested, default build refuses every write (PTY, files byte-identical). The scratch-owner feature is a compile-time bypass for the try-it only, off by default; installs use default features. Named in Merge Danger.

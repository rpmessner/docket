# Review

## Round 1 (2026-12-23, coordinator t5cg)
Accepted. One-line cause: a headless GPUI platform per test leaked ~25 dispatcher threads each; now one shared text system per process (non-macOS branch only). Full run peaks at 32 threads, all 1136 tests pass.

# PR #661: recapture after contract v4

Captured: a395423dd399452f81d83648320fc44ebbbfc15a d1e850435b47591310a08f108ab0e29de339c483

Merged `origin/main` after #660 without conflicts. The merge required no follow-up edits. Nothing was pushed.

## Pictures

Recaptured all six pairs in the [existing manifest](evidence/manifest.json) without changing the manifest or file names. Both sides used `cargo build --locked -p docket-cli --bin docket` in the normal dev profile. Both ran in one private Sway session at 1600 × 900 with the same light palette, made-up harbour data, offline Herdr socket, and fake forge endpoint.

| Pair | Changed pixels from previous before | Changed pixels from previous after |
| --- | ---: | ---: |
| `desk-links` | 0 | 0 |
| `queue-links` | 0 | 0 |
| `back-link` | 0 | 0 |
| `browser-link` | 0 | 0 |
| `backlog-fold` | 0 | 0 |
| `show-more-fold` | 0 | 0 |

All 12 images are pixel-identical to their counterparts in round 4. There are no visual differences to attribute to #660. Each pair still shows the expected difference between base and head.

## Checks

- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` passed every stage, including all 1,272 window tests. `docket check` returned valid with unrelated warnings in both checkouts.
- In private Sway, clicking the Backlog title folded the group on head but not on base. Enter reopened it and Space folded it again. On head, Results aligned with the queue heading.
- Verified all 12 installed PNGs against the new captures and confirmed the manifest was unchanged. The remote main tip still matched the captured base. Both capture windows and private Sway exited.

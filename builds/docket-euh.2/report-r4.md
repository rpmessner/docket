# PR #661: recapture on main

Captured: 49442d11c5a8e3e034f230a751bbb38f9b713a2c 58842d48288da3126d947fbcdf5774682897f870

Merged the fetched `origin/main` into the feature branch. The Settings Back link keeps main's conditional padding, and the move comparison returns to Settings through the shared Back link. The return action is unchanged. The merge is committed locally and was not pushed.

## Pictures

Recaptured all six pairs in the [same manifest](evidence/manifest.json), keeping the file names and order. Both sides used `cargo build --locked -p docket-cli --bin docket` in the normal `dev` profile. They ran in the same private Sway session at 1600 × 900 with the same light palette, made-up harbour data, offline Herdr socket and fake forge endpoint.

Compared each new image pixel for pixel with the old image on the same side:

| Pair | Previous before → new before | Previous after → new after |
| --- | --- | --- |
| `desk-links` | 0 changed pixels | 0 changed pixels |
| `queue-links` | 0 changed pixels | 0 changed pixels |
| `back-link` | 0 changed pixels | 0 changed pixels |
| `browser-link` | 0 changed pixels | 0 changed pixels |
| `backlog-fold` | 0 changed pixels | 0 changed pixels |
| `show-more-fold` | 0 changed pixels | 0 changed pixels |

There are no new visual differences to attribute. Main's Settings migration changes and the conflict resolution are outside the six pictured views. The expected before/after differences remain in all six pairs.

## Checks

- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. All 1,272 window tests passed. `docket check` returned valid with unrelated ticket warnings.
- In private Sway, the Backlog title folded the group on head but not on base. Enter reopened it and Space folded it again. Results aligned with the queue heading on head. Verified all 12 installed PNGs against the new captures and confirmed no scratch windows remained.

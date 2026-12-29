# docket-c9s.7: merge main and recapture

Captured: f0b9d14a47ba9e59f39e7d67f58d98aa525ff9bc ed99cbf6e720e3742f946aea5dff3016e0f6e48a

Cached `origin/main` (`f0b9d14a`) contains "Merge pull request #575". I merged it into `feat/docket-c9s.7-origin` with no conflicts, producing head `ed99cbf6e720e3742f946aea5dff3016e0f6e48a`. No other changes. Not pushed.

## Pictures

Both changes recaptured: before = a separate build of `f0b9d14a`, after = this head. Private headless Sway, same made-up Relay fixture, `launcher.json` only in the fixture home, same crops. I looked at the 1198 dark after and the 658 light before; the rows are as in round 2. Raised by and Source align on the three attributed rows, and the older ticket keeps `Origin · Filed Dec 18`.

`~/dev/utils/docket/builds/docket-c9s.7/evidence/manifest.json` (a list of two rows, absolute paths):
- `origin-1198-dark`: `…/evidence/origin-1198-dark-before.png`, `…/origin-1198-dark-after.png`
- `origin-658-light`: `…/evidence/origin-658-light-before.png`, `…/origin-658-light-after.png`

## Gate

`cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-c9s.7 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` passed (exit 0) at HEAD `ed99cbf6e720e3742f946aea5dff3016e0f6e48a`; `gates.json` tip matches. Gate terminal `t7sh` has exited. No test sessions started.

## Review notes

Only a clean merge of main plus recaptured pictures this round; the round 2 review in `report-r2.md` stands (Standards, Spec and Risk findings, rollout behaviour, c9s.6 file overlap). Tests were not rerun separately; the gate covers them.

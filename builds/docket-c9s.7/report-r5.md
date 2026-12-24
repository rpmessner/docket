# docket-c9s.7: recapture after merged main (#579)

Captured: 0456d745106f3dd46257d12b013cb8b2dca4ce0b c8dce46ee998d3bff1a64a276912223b26ed064e

No code changed. Head is `c8dce46ee998d3bff1a64a276912223b26ed064e`, not pushed; the worktree is clean.

## Pictures

Before = a separate build of `0456d745`; after = this head `c8dce46e`. Private headless Sway, same made-up Relay fixture, `launcher.json` only in the fixture home, same click path (queue menu, Go approvals, Review work approvals) and the same crops (640x368 at +553+178 for 1198 dark; 636x368 at +12+222 for 658 light).

**The pictures do not differ from round 4.** I compared each new crop to the round 4 file with ImageMagick `compare -metric AE`: 0 differing pixels for all four (`origin-1198-dark-before`/`-after`, `origin-658-light-before`/`-after`). I also looked at the full frames and the crops: Raised by and Source align on the three attributed rows; the older ticket keeps `Origin · Filed Dec 18`.

The PNGs in `evidence/` were rewritten from the new captures (same pixels). `~/dev/utils/docket/builds/docket-c9s.7/evidence/manifest.json` is a list of two rows with absolute paths; its content was already correct, so it is unchanged:
- `origin-1198-dark`: `~/dev/utils/docket/builds/docket-c9s.7/evidence/origin-1198-dark-before.png`, `~/dev/utils/docket/builds/docket-c9s.7/evidence/origin-1198-dark-after.png`
- `origin-658-light`: `~/dev/utils/docket/builds/docket-c9s.7/evidence/origin-658-light-before.png`, `~/dev/utils/docket/builds/docket-c9s.7/evidence/origin-658-light-after.png`

`builds/docket-c9s.7/pr.md` now says `Captured: 0456d745106f3dd46257d12b013cb8b2dca4ce0b c8dce46ee998d3bff1a64a276912223b26ed064e`. Its last line still says the final gate passed at `1312938f`; that is the last gate run, and I did not rerun it (nothing changed). Update that line if you want it at the new head.

## Cleanup

The scratch Sway and Docket processes exited after each capture. The temporary `before` worktree (scratchpad) was removed. No test sessions started.

## Review notes

Nothing to review: no code changed. The round 2 review in `report-r2.md` stands. The c9s.6 queue hint is still not in the pictures (the fixture has no queue forecast); tests cover it.

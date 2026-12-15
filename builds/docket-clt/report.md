# docket-clt — ready for coordinator verification

## Try it
Open an Active epic in Graph, use ← and → by button and key until they stop, then pick a Finished epic from the map and repeat: each walk stays in its category and the end arrow dims.

Native GPUI, no browser preview, database, walkthrough or recording. No scratch terminals or desktop windows opened. Headless fixtures seed their own temporary repositories.

## Changes and evidence
The existing Next/Previous transitions now use one neighbor lookup for availability and movement. It reads the focused diagram's current group, map filter and project diagrams in map order. Plain Left/Right use those same transitions. The map, category assignment, overall epic counter and history rules are unchanged.

Before the fix, the model went from 0 to 1 instead of 3 and the rendered Active Previous click wrapped to Finished test-4. Afterward the model walked all four groups both ways, refused at the ends and respected a hidden group. GPUI tests covered map filtering, singleton categories, All projects opening the selected project, a focused epic finishing on reload, and unchanged history on disabled clicks and keys. Inspected both end styles at 658 and 1198 in `/home/rpmessner/dev/utils/docket-grapharrows/target/arrows/offscreen-fixture-{658,1198}-test-{1,5}.png`.

## Review against c2ec924e8316dff29ef890cbcac38eb87303b69b
- Standards: fixed the disallowed fixture write found by Clippy. State-machine-skeleton: reused navigation table events and extended their target guard, no new state or parallel transition path. No open findings.
- Spec: three existing tests used cross-category arrows as setup. Switched to map tiles or direct epic focus so they still check reload, unassigned work and blocker return behavior. Added singleton coverage. No open findings.
- Risk: no persistence, wire format, public API, shared config or concurrency changes. History, Alt-arrow and divider tests passed. No open findings.

## Final gate
`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited 0 after fixes. Full output: `/home/rpmessner/dev/utils/docket-grapharrows/target/docket-clt-gate.txt`.

```text
test result: ok. 354 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 22.62s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (649 tests, 0 expectations)
Ran 10 tests in 0.256s
OK
```

Main-checkout `docket check`: valid, no errors, 33 unrelated warnings. Pre-existing untracked ticket in the build checkout left untouched.

## Commits
- ba5e26dda28cdcb9c8c256d3c6623d1630d3427e
- b59705ddb90a734d0f117731bce97cefd018d52d

Remaining: coordinator publication, owner verification and ticket close. No push or PR from this session.

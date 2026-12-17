# docket-pos — Lettered

## Summary

The grid puts the full option names in `A · name` and `B · name` headings. The buttons show `Pick A` and `Pick B` on one line, including when paging. Accessible labels and submitted answers retain the full names. Loaded grid previews keep their rounded dark surrounds, with separate hover and focus outlines. Pictures wider than 5:1 show a magnified center crop. Open a preview to see the full picture.

Branch `fix/docket-pos-pick-grid`: `d3c9dd16` (grid and regressions), `ff459189` (letter conversion, lint fixes and explicit two-option containment test).

## Evidence

Captured: 1c1937b2ec5bd116ee19a7dfde5bf93d5a3cb497 ff459189d77d3dc419ba839266d816839f0fed34

`builds/docket-pos/evidence/manifest.json` lists eight whole-window `Request::Shot` PNGs: before and after for `docket-pos/658-dark-hover`, `docket-pos/658-light-rest`, `docket-pos/1198-dark-rest`, `docket-pos/1198-light-focus`. Synthetic North Pier forecast, two 35-character names, ordinary Wind and 8:1 Waves charts. Hover targets the first Wind option; focus presses it and moves the pointer away. The base cannot focus that preview. The capture-only fixture and input hook were removed before verification.

Compared decoded RGB with the design round's current and Lettered images at `9863dbef`: zero differing pixels outside the generated question ID in all eight comparisons. The 658 before shows overlapping labels and square hover fill. The after shows separate centered labels and a rounded outline.

Before implementation four rendered tests failed and the legacy test passed. Final focused run: 6 passed, 0 failed. The two-option test checks both headings, button heights, horizontal separation and containment at 658 and 1198, then picks B and reads the full approved option from a linked checkout. Pixel checks cover the rounded corner, surround, hover/focus and magnification of a 16:1 image.

## Review notes

- Standards — Ready. Reviewed the three-file diff against `1c1937b2`. Fixed the first gate's disallowed conversion fallback and RGB literal warnings. No suppression, new state machine, platform hook or configuration change in the final diff.
- Spec — Ready. Heading and button letters use the pictured column's absolute position, not its page slot. The explicit two-option card-bounds case covers the Mac report. The viewer and legacy layout keep full names. No outstanding findings.
- Risk — Ready. No persistence, wire, public API, shared configuration or concurrency changes. `Response::Pick` still receives the original option key. The linked-reader and paging tests passed. Cropping hides panorama ends by design.
- Not verified: native Mac rendering, physical keyboard activation and assistive technology. Verification was offscreen on Linux. No live window or scratch terminal started.

## Try it

In this worktree run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-window --locked --lib input_tests::design::grid`. Expect six passes. Open `builds/docket-pos/evidence/658-dark-hover-after.png` in the main checkout to inspect the original failure case. After installation, expand a two-option design question, hover the first preview and pick B; expect a rounded outline and the second full option name in the answer. Native GPUI, no browser preview unit, owner, URL, database seed, walkthrough JSON, recording or video applies.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 at `ff459189`. Window: 654 passed, 0 failed. The CLI fixture printed missing evidence/recommendation warnings; no compiler warnings. Final checks:

```text
advisories ok, bans ok, licenses ok, sources ok
text guard ok (1098 tests, 0 expectations)
Ran 10 tests in 0.652s
OK
Ran 29 tests in 0.164s
OK
```

`git diff --check` clean; main-checkout `docket check` valid, no errors. Worktree clean. No remaining build work. Integration advanced during the build; these captures are for the brief's pinned base. Coordinator owns integration, publication and install.

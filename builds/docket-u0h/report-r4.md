# docket-u0h report (round 4): complete

Branch feat/docket-u0h-results-tab, worktree ~/dev/utils/resultstab. Not pushed, no PR. Final HEAD **0dcda04a522495e7fff17a72582143b999405072**. Your pick "As built" (docket-q-9ab70292733a4a86) covers all seven views; no product code changed this round.

## What changed
- Merged the integration tip each time you said it moved:
  - 8d8483a8 (#404) → afa07e3c
  - d84186e2 (#405) → f9a85623
  - 41e73bb4 (#406) → 5ceaba5e
  - 0f10ad63 (#407) → 4d4f79ec
  - 775bfab0 (#408) → 0dcda04a
- One conflict, in #406: `crates/docket-window/src/lib.rs`, where my `mod results;` met #406's `mod revision;`. I kept both. That merge commit went through using the accepted form: `git add`, `git ls-files -u` empty, then the commit alone in its own tool call. The other merges were clean.
- 7e5e2dec `fix(cli): drop redundant BTreeMap paths in capacity`: exactly your edit (the `scores` field type, `fn scores`'s return type and its early return; the serde string untouched).
- Retook all seven before/after captures at the final tip and head. `builds/docket-u0h/evidence/manifest.json` is a plain list of seven `{change, before, after}` rows; the change names are unchanged (`docket-u0h/<view>`).

Captured: 775bfab03940cfee1b79d73a29234ade7e54fbea 0dcda04a522495e7fff17a72582143b999405072

## Evidence
- **Captures:**
  - after: `capture_results_tab` at 0dcda04a, with U0H_SHOTS set;
  - before: the round-3 throwaway capture test, run on a detached checkout of 775bfab0 and never committed. The branch was restored afterwards and the tree is clean.
  - `input_tests::results`: 6 passed.
- **Match against the approved pictures:** across the merges I viewed every one of the seven after-captures at least once, two or more after each merge, including after-sent-back-1198-dark and after-accepted-658-light at the final head. Each still matches its approved picture in layout, copy and states. The Building glyph spins now, so its angle can differ between frames. The scrolled comment view sits a few pixels off the approved picture; its top line is clean. Times and Backlog (3) come from the test data.
- **Gate:** run without the outer flock, as instructed: `timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-u0h --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` from the main checkout → `check_gate docket-u0h: ok`, `gates feat/docket-u0h-results-tab: ok`. gates.json records tip 0dcda04a…, exit 0, 2026-12-19T18:04:21Z. Earlier runs at 7e5e2dec, f9a85623, 5ceaba5e and 4d4f79ec also passed.

## Review notes
Unchanged from report-r3 apart from the merges. Merge danger stands: from the first `docket review report`, docket versions from before this change can't read the question list. The `docket/review` guard-inventory entry still needs its guard review.

## Try it
Native window, no preview. The steps are the same as in report-r3. No terminals or scratch windows were started.

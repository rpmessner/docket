# docket-1ob · Resting pull card screenshots

Owner decision `docket-q-54eb0bb16417919b`: A, header button. Recorded in `docs/specs/docket.md`. [Design comparison](design.html).

Project pull cards now show “View N screenshots” for eligible images. Counting happens when parsing the listing. Clicking loads just that pull through the reader’s existing path and opens the first available image. Partial failures show the unavailable count; total failure offers Retry. No thumbnails, new hosts, viewer changes or approval changes.

Commits: `7bf0221` feature, rendered tests and spec; `e67c6cc` transition table and gallery reuse coverage. Tested HEAD `c8e4bbb8b52e25208565b4eb0f714feb18e0505c` merges `origin/feat/docket-dnc.37.3-split-desk` at `975e8d7` before the gate. The remote subsequently advanced to `25796cc` (documentation and records only). No push, PR or ticket close. The pre-existing untracked `tickets/docket-1ob.md` remains untouched in this worktree.

## Evidence

| Window | Before | After |
| --- | --- | --- |
| 658 | [Before](evidence/before/658-resting.png) | [After](evidence/after/658-resting.png) |
| 1198 | [Before](evidence/before/1198-resting.png) | [After](evidence/after/1198-resting.png) |

GPUI offscreen renders at 2×. The entire RGB difference fits the 292 × 64 physical pixel button in each image. No shift in title, row height or Approve. The initial pointer test failed on the old UI with `missing View 2 screenshots`.

## Review

Compared with `747a92354c80a3a4f39d05d542bff2e43dc9ca21`, separating the incoming integration changes from the seven feature files. Reviewed locally without agents.

### Standards

Important, fixed: click, retry and completion rules initially lived in branches. `pulls/images.rs:21` now declares them with `docket_fsm::machine!` and tests `TABLE`, deriving state from the existing description, not a separate queue. No lint exceptions or protected config edits. No open findings.

### Spec

No open findings. At both widths a real pointer click starts the slideshow, not the reader. The test checks zero prior requests, two distinct images from a table with a duplicate, first slide, Escape, exact nonzero scroll offset and button bounds, reopening, Right, no additional requests, and no new approval record. Separate tests exercise partial failure and retry. Unsupported images do not produce a button. No change to combined project navigation rows, remote read-only rows or question cards.

### Risk

No open critical or important findings. The button stops propagation. Only the current card’s completed description may auto-open; a replaced request cannot populate the next description (`pulls/images.rs:399`, allocation identity). The head, URL, body and active list are checked before showing. Reader and card share the cache, decoder and eligible URL selection; the count is skipped by serde. No feature persistence, wire, public API or shared config changes. The focused run exercised the actual rendered card, old reader, host checks and failed-image approval path: `8 passed; 0 failed`. A late response during a live repo switch was reviewed in code, not timed against a real network.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited **0** on the merged HEAD. Local log: `target/gate-1ob.log`. Format and Clippy passed. Rust test summaries total 582 passes including the boundary recheck; CLI fixtures printed missing evidence/recommendation warnings. Main-checkout `docket check`: valid, unrelated ticket warnings.

```text
test result: ok. 330 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 19.55s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (586 tests, 0 expectations)
Ran 10 tests in 0.274s
OK
```

## Try it

After coordinator installation, open Pull requests in a project and scroll to a card with images. Click View screenshots, press Right, then Escape. The same card should remain in place with Approve untouched. The header button is absent on text-only cards.

Reproduce offline from this worktree with a fresh capture directory:

```sh
shots=$(mktemp -d)
nice -n 19 env DOCKET_PANE_SHOTS="$shots" CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test -p docket-window --offline --locked --lib -- screenshot pulls::images pull_failed_image
```

Native GPUI only: no preview unit, owner, browser URL, walkthrough JSON, database, recording or video. The test seeds temporary Git repos, stub gh responses and local PNGs. No desktop windows or scratch terminals started.

## Remaining

Coordinator owns publication and close-out. I recommend the same shortcut for question cards with image evidence if the owner wants it, using their existing evidence viewer rather than pull downloads. Not built or ticketed here.

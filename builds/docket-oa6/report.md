# docket-oa6 · Build round

Owner pick `docket-q-f19ce81345e522c2`: **A, inline**. Implemented on `feat/docket-oa6-rich-steps`, after fast-forwarding to the then-current integration branch `3bbaae8`. Not pushed, installed, merged or closed. No scratch terminals or desktop windows. The only untracked worktree file is the pre-existing `tickets/docket-oa6.md`.

- `1cdf09ef087658a84fae87faad5fc61b498b49ff` — record, validation, CLI, tests, catalog, help fixture, skill and spec.
- `f0fdd6df226718fb75bb9e000a8305127e54d3ea` — inline cards, Copy per command, slideshow and rendered pointer tests.
- `99b5eb1df7da1400aa1364b628e79b76becdd794` — move image URL validation into forge.

## Try it

Native GPUI; no preview service, browser walkthrough, seed database or recording applies. Open the offscreen captures below, or run `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --locked -p docket-window --lib steps::rich` in this worktree. To regenerate the captures, set `DOCKET_STEP_SHOTS` to an empty absolute directory. The fixture uses a private git checkout, fake gh and a generated chart.

| Width | Existing list on 3bbaae8 | New list | Show actions |
|---|---|---|---|
| 658 | [Before](evidence/before-658.png) | [Rest](evidence/after-rest-658.png) | [Open](evidence/after-open-658.png) |
| 1198 | [Before](evidence/before-1198.png) | [Rest](evidence/after-rest-1198.png) | [Open](evidence/after-open-1198.png) |

Before uses the existing six-step fixture; after uses the four approved fictional steps. All six PNGs verified at 2×. In the Coast card, Show actions reveals the five commands with their expected results. Click the title to collapse. Copy on action 3 copies only `album preview coast --size 320`; it does not run anything or mark progress. The chart opens in the slideshow. The machine label does not route or execute commands.

## Build review

Reviewed in-session against `900cbd39c9d8ece066b5acd9f1af6af3d9dde0f3`, isolating the three feature commits from the required integration fast-forward. `git diff --check 3bbaae8..HEAD` clean.

- Standards: first full gate caught host-specific URL parsing in the record module. Moved it into `forge.rs`, reran `forge_boundary`, CLI rich steps, clippy and full gate. No protected files changed by feature commits. Reused theme tokens, including existing yellow for warnings, the current step outcome machine, pull image decoder/cache and slideshow. No new progress state.
- Spec: CLI tests went red before implementation; they now cover order, grouping, image origin and URL rules, rejection with guidance, no partial records and retained fields through Done. Core checks byte-for-byte round-trip of a canonical pre-feature record. Rendered test initially exposed Done while collapsed; now pointer clicks at both widths verify opening, collapsing, all five clipboard values, unchanged records, Cannot do/cancel, Add result/Done & send and Done. Two-picture test checks direct entry and arrow navigation. Matched note and image caption placement to A after inspecting renders. No open blocking findings.
- Risk: absent `details` stays absent on serialization, including version hashing. New rich records require updated readers; deploy CLI and window together. The separate remote-machine UI was not redesigned; `--machine` is a local label only. Creation checks the repository origin and immutable URL format offline, not remote branch ancestry or image availability. Real network fetching and installation were not exercised. Existing `--copy` remains for legacy standalone use; `--run` requires an action with an expectation. No merge or approval code changed.

## Build gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Summed Rust result lines: 588 passed, 0 failed, 0 ignored (includes gate boundary recheck). Log `/tmp/oa6-final-gate.log`. Main `docket check` valid, 0 errors, 31 repository warnings. No pending build work; coordinator owns integration, publication, owner trial and ticket close. Integration advanced after the initial fast-forward.

```text
text guard ok (592 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.293s

OK
```

---

# docket-oa6 · Design pass (archived before the pick)

[Compare A (inline) and B (focus)](design.html). I recommend A: all five expected results stay beside their commands for comparison. The coordinator presented the options as docket-q-f19ce81345e522c2. Waiting for the owner's choice. No feature changes, installation, commits, publication or scratch terminals.

## Evidence

- DOCKET_STEP_SHOTS offscreen GPUI: `input_tests::wake::steps::rich_preview` passed. The temporary test-only spike was removed. `design/` contains 16 fictional PNGs: both lists and open states plus B’s other four actions at both widths. Verified all 16 relative image sources, full-size links and 2× pixel widths (1316 and 2396). Checked the local page in headless Chromium at 1440 × 1100. No server, database or walkthrough applies.
- `docket step ls --json` is spelled `docket step list --json` here. No open steps; reviewed historical wording via `--all`. Several requests buried where to run a command or what to report among several actions. The proposal separates those fields. `docket check` in main: valid, no errors, 30 existing warnings.

## Review

No committed diff to review: HEAD equals 900cbd39c9d8ece066b5acd9f1af6af3d9dde0f3. Reviewed the evidence directly. Final tracked diff empty; pre-existing untracked ticket untouched in the worktree.

- Standards: fixed the clipped chart caption in the narrow split pane and removed a fixture deprecation banner. Followed the measured Herdr reference for command and Copy sizing and attention colour. By proximity, each expected result sits closer to its command than to the next action. No open critical or important findings.
- Spec: both options include all four cases, separate Copy controls, owner responses, image viewer policy, fields, refusals and compatibility. Position is not completion. No missing design deliverables found.
- Risk: no persistent, wire, public API, config or concurrency changes. B makes Done available before the last action; the page calls out that trade-off. Actual interaction, legacy decoding and validation tests belong to the build round, not these static renders.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` on the restored checkout: exit 0. Rust result summaries: 582 passed, 0 failed. Local log `/tmp/oa6-gate.log`.

```text
text guard ok (586 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.296s

OK
```

Remaining: await the coordinator's relay. Build the chosen format, CLI and cards only in the next authorized round. Ticket left in progress.
